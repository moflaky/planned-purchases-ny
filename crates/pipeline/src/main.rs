//! The daily job's command line. The work is in `pp_pipeline::job`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use pp_core::{Date, UtcTimestamp};
use pp_pipeline::job::{self, Options};
use pp_pipeline::replay::Replay;
use pp_pipeline::report::{Report, one_line};
use pp_source_ny::{NewYork, UreqHttp};
use time::format_description::well_known::Rfc3339;

const USAGE: &str = "\
usage: pipeline --last-good <url or path> --out <file> [options]
  --report <file>    write the report as Markdown
  --first-run        allow publishing when there is no last good file
  --allow-drop       allow listed projects to fall by more than 20%
  --replay <file>    read made-up filings from a file instead of the state
  --config <dir>     sorting rules (default: config)
  --labels <dir>     labeled filings (default: fixtures/labels)";

/// Filings received from this day on are in the site's window.
const SINCE: &str = "2025-01-01";

struct Args {
    options: Options,
    report: Option<PathBuf>,
    replay: Option<PathBuf>,
}

fn parse(mut words: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut last_good = None;
    let mut out = None;
    let mut report = None;
    let mut replay = None;
    let mut config = PathBuf::from("config");
    let mut labels = PathBuf::from("fixtures/labels");
    let (mut first_run, mut allow_drop) = (false, false);
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--last-good" => last_good = Some(value()?),
            "--out" => out = Some(value()?.into()),
            "--report" => report = Some(value()?.into()),
            "--replay" => replay = Some(value()?.into()),
            "--config" => config = value()?.into(),
            "--labels" => labels = value()?.into(),
            "--first-run" => first_run = true,
            "--allow-drop" => allow_drop = true,
            _ => return Err(format!("unknown option {word:?}")),
        }
    }
    Ok(Args {
        options: Options {
            since: Date::try_from(SINCE.to_string()).map_err(|e| e.to_string())?,
            config,
            labels,
            last_good: last_good.ok_or("--last-good is required")?,
            out: out.ok_or("--out is required")?,
            first_run,
            allow_drop,
        },
        report,
        replay,
    })
}

/// The present moment in UTC, to the second.
fn now() -> Result<UtcTimestamp, String> {
    let now = time::OffsetDateTime::now_utc();
    let text = now
        .replace_nanosecond(0)
        .map_err(|e| e.to_string())?
        .format(&Rfc3339)
        .map_err(|e| e.to_string())?;
    UtcTimestamp::try_from(text).map_err(|e| e.to_string())
}

/// The report, and why the run was refused if it was.
fn run(args: &Args) -> (Report, Option<String>) {
    let mut report = Report::default();
    let done = attempt(args, &mut report);
    (report, done.err())
}

fn attempt(args: &Args, report: &mut Report) -> Result<(), String> {
    let now = now()?;
    let site = UreqHttp::default();
    let outcome = match &args.replay {
        None => job::run(&NewYork::new(), &site, &args.options, now, report),
        Some(path) => {
            let text = fs::read_to_string(path).map_err(|e| e.to_string());
            let replay: Replay = text
                .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let source = NewYork::with_http(replay);
            job::run(&source, &site, &args.options, now, report)
        }
    };
    outcome.map_err(|refusal| refusal.to_string())
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("pipeline: {problem}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let (report, refusal) = run(&args);

    if let Some(path) = &args.report
        && let Err(cause) = fs::write(path, report.markdown(refusal.as_deref()))
    {
        // The report is for people. Failing to write it must not hide the result.
        eprintln!(
            "pipeline: cannot write the report {}: {cause}",
            path.display()
        );
    }
    match refusal {
        None => {
            println!("pipeline: {}", report.summary());
            ExitCode::SUCCESS
        }
        Some(why) => {
            // One line: the message may quote the state, and a line starting
            // with `::` would be read by GitHub Actions as a command.
            eprintln!("pipeline: refused: {}", one_line(&why));
            ExitCode::FAILURE
        }
    }
}
