//! The daily job, run as the workflow runs it, on made-up filings. Nothing here
//! reaches the state's site or the live one.

mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use common::{repo, rules};
use pp_core::{Batch, Date, Filing, ProjectsFile, Source, StageLabel, Status, UtcTimestamp};
use pp_pipeline::job::{self, Options, Refusal};
use pp_pipeline::replay::Replay;
use pp_pipeline::report::Report;
use serde_json::{Value, json};

const MRI: &str = "Add one MRI unit to the imaging department.";

/// An empty folder of its own for one test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }

    /// A last good file listing `n` projects.
    fn last_good(&self, n: usize) -> String {
        let file = json!({
            "schema_version": 1,
            "generated_at": "2026-01-02T00:00:00Z",
            "projects": vec![json!({}); n],
        });
        self.file("last.json", &file.to_string())
    }
}

fn row(id: usize, status: &str, description: &str) -> Value {
    json!({
        "con_project_number": id.to_string(),
        "facility_name": "Example Hospital (made up)",
        "application_received_date": "2025-03-01T00:00:00.000",
        "project_status": status,
        "project_status_date": "2025-04-01T00:00:00.000",
        "project_description": description,
    })
}

/// `n` open filings that are listed.
fn listed(n: usize) -> Vec<Value> {
    (1..=n).map(|id| row(id, "Under Review", MRI)).collect()
}

struct Run {
    succeeded: bool,
    stderr: String,
    out: PathBuf,
    report: String,
}

impl Run {
    fn file(&self) -> ProjectsFile {
        assert!(self.succeeded, "{}", self.stderr);
        serde_json::from_str(&fs::read_to_string(&self.out).unwrap()).unwrap()
    }

    /// Refused for this reason: a failing exit, and no output of any kind.
    fn refused(&self, why: &str) {
        assert!(!self.succeeded, "published: {}", self.stderr);
        assert!(self.stderr.contains(why), "{}", self.stderr);
        assert!(self.report.contains("Refused"), "{}", self.report);
        assert!(!self.out.exists(), "an output file was left behind");
        assert!(!self.out.with_extension("json.part").exists());
    }
}

/// Runs the program. An output file from an earlier run is put there first.
fn pipeline(dir: &Scratch, replay: &Value, last_good: &str, more: &[&str]) -> Run {
    let replay = dir.file("replay.json", &replay.to_string());
    let out = dir.file("projects.json", "left over from an earlier run");
    let report = dir.path("report.md");
    let done = Command::new(env!("CARGO_BIN_EXE_pipeline"))
        .current_dir(repo("."))
        .args(["--replay", &replay, "--last-good", last_good])
        .args(["--out", &out, "--report", &report])
        .args(more)
        .output()
        .unwrap();
    Run {
        succeeded: done.status.success(),
        stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
        out: out.into(),
        report: fs::read_to_string(report).unwrap_or_default(),
    }
}

fn rows(rows: Vec<Value>) -> Value {
    json!({ "rows_updated_at": 1_767_000_000, "rows": rows })
}

#[test]
fn a_good_run_writes_a_file_that_meets_the_contract() {
    let dir = Scratch::new("good");
    let mut filings = listed(2);
    filings.extend([
        row(10, "Project Complete", MRI),
        row(11, "Project Complete", "Repave the parking lot."),
        row(12, "Under Review", "Repave the parking lot."),
        row(13, "Under Review", ""),
        row(14, "A wording nobody has seen", MRI),
        json!({ "con_project_number": "15", "facility_name": "No dates (made up)" }),
    ]);
    let run = pipeline(&dir, &rows(filings), &dir.last_good(2), &[]);

    let file = run.file();
    file.validate().unwrap();
    let ids: Vec<&str> = file.projects.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["1", "2"]);
    // Filing 11 is closed and was never listed, so it is not there.
    assert_eq!(file.closed_ids, ["10"]);
    assert_eq!(file.equipment_types, rules().equipment_types());

    let schema = fs::read_to_string(repo("contract/projects.schema.json")).unwrap();
    let schema = jsonschema::validator_for(&serde_json::from_str(&schema).unwrap()).unwrap();
    let written: Value = serde_json::from_str(&fs::read_to_string(&run.out).unwrap()).unwrap();
    assert!(schema.is_valid(&written));

    for expected in [
        "8 filings, 7 returned, 1 left out, 4 open, 2 listed (mri 2), 1 closed ids, 1 in review",
        "    15 no application_received_date",
        "    14 project_status \"A wording nobody has seen\"",
        "### Open filings for a person to review (1)\n\n    13 ",
    ] {
        assert!(run.report.contains(expected), "{expected}\n{}", run.report);
    }
}

#[test]
fn a_failed_fetch_is_refused() {
    let dir = Scratch::new("fetch");
    let run = pipeline(&dir, &json!({ "fail": 400 }), &dir.last_good(1), &[]);
    run.refused("the fetch from the state failed: HTTP status 400");
}

#[test]
fn a_fetch_that_differs_from_the_count_is_refused() {
    let dir = Scratch::new("count");
    let replay = json!({ "count": 3, "rows": listed(2) });
    let run = pipeline(&dir, &replay, &dir.last_good(2), &[]);
    run.refused("the state counts 3 rows but sent 2");
}

#[test]
fn a_fetch_of_nothing_is_refused() {
    let dir = Scratch::new("nothing");
    // Even the first run, and even if a fall is allowed.
    let run = pipeline(
        &dir,
        &rows(vec![]),
        &dir.path("none"),
        &["--first-run", "--allow-drop"],
    );
    run.refused("the state returned no filings");
}

#[test]
fn a_fall_of_exactly_a_fifth_passes_and_more_is_refused() {
    let dir = Scratch::new("drop");
    let last = dir.last_good(10);
    assert_eq!(
        pipeline(&dir, &rows(listed(8)), &last, &[])
            .file()
            .projects
            .len(),
        8
    );

    let run = pipeline(&dir, &rows(listed(7)), &last, &[]);
    run.refused("listed projects fell from 10 to 7");

    let run = pipeline(&dir, &rows(listed(7)), &last, &["--allow-drop"]);
    assert_eq!(run.file().projects.len(), 7);
}

#[test]
fn closed_filings_do_not_make_up_for_open_ones() {
    let dir = Scratch::new("closed");
    let mut filings = listed(7);
    filings.extend((20..30).map(|id| row(id, "Project Complete", MRI)));
    let run = pipeline(&dir, &rows(filings), &dir.last_good(10), &[]);
    run.refused("listed projects fell from 10 to 7");
}

#[test]
fn a_wrongly_sorted_labeled_filing_is_refused() {
    let dir = Scratch::new("labels");
    let case = json!({
        "id": "7", "received_on": "2025-01-02", "facility": "Made up", "status": "Under Review",
        "cost": null, "description": MRI, "label": [], "group": null,
    });
    dir.file("a.json", &json!({ "filings": [case] }).to_string());
    dir.file("b.json", r#"{"filings":[]}"#);
    dir.file("c.json", r#"{"filings":[]}"#);
    dir.file("application-types.json", r#"{"application_types":{}}"#);
    let labels = dir.0.display().to_string();
    let run = pipeline(
        &dir,
        &rows(listed(2)),
        &dir.last_good(2),
        &["--labels", &labels],
    );
    run.refused("1 labeled filings are sorted wrongly: a:7");
}

#[test]
fn missing_rules_or_labels_are_refused() {
    let dir = Scratch::new("missing");
    let none = dir.path("none");
    for (option, why) in [
        ("--config", "the sorting rules cannot be read"),
        ("--labels", "labeled filings are sorted wrongly"),
    ] {
        let run = pipeline(&dir, &rows(listed(2)), &dir.last_good(2), &[option, &none]);
        run.refused(why);
    }
}

#[test]
fn the_first_run_has_to_be_asked_for() {
    let dir = Scratch::new("first");
    let none = dir.path("none.json");
    let run = pipeline(&dir, &rows(listed(2)), &none, &[]);
    run.refused("there is no live projects.json");
    let run = pipeline(&dir, &rows(listed(2)), &none, &["--first-run"]);
    assert_eq!(run.file().projects.len(), 2);
}

#[test]
fn an_unreachable_last_good_file_is_refused_even_on_a_first_run() {
    let dir = Scratch::new("unreachable");
    // Nothing listens on port 1 of this computer.
    let url = "https://127.0.0.1:1/projects.json";
    let run = pipeline(
        &dir,
        &rows(listed(2)),
        url,
        &["--first-run", "--allow-drop"],
    );
    run.refused("cannot read the live projects.json");
}

#[test]
fn a_corrupt_last_good_file_is_refused_even_on_a_first_run() {
    let dir = Scratch::new("corrupt");
    let last = dir.file("last.json", r#"{"schema_version":1,"projects":["#);
    let run = pipeline(
        &dir,
        &rows(listed(2)),
        &last,
        &["--first-run", "--allow-drop"],
    );
    run.refused("cannot read the live projects.json");
}

#[test]
fn the_last_good_file_may_be_the_output_file() {
    let dir = Scratch::new("same");
    let replay = dir.file("replay.json", &rows(listed(2)).to_string());
    let out = dir.path("projects.json");
    for first_run in [true, false] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pipeline"));
        command.current_dir(repo(".")).args([
            "--replay",
            &replay,
            "--last-good",
            &out,
            "--out",
            &out,
        ]);
        if first_run {
            command.arg("--first-run");
        }
        assert!(command.status().unwrap().success());
    }
}

// The real source cannot produce the two faults below, so these hand the job a
// batch directly. A second source could.

struct Fixed(Batch);

impl Source for Fixed {
    type Error = std::convert::Infallible;

    fn fetch(&self, _: Date) -> Result<Batch, Self::Error> {
        Ok(self.0.clone())
    }
}

fn run_batch(name: &str, filings: Vec<Filing>, source_count: usize) -> (Result<(), Refusal>, bool) {
    let dir = Scratch::new(name);
    let now = UtcTimestamp::try_from("2026-01-02T00:00:00Z".to_string()).unwrap();
    let options = Options {
        since: Date::try_from("2025-01-01".to_string()).unwrap(),
        config: repo("config"),
        labels: repo("fixtures/labels"),
        last_good: dir.last_good(1),
        out: dir.path("projects.json").into(),
        first_run: false,
        allow_drop: false,
    };
    let source = Fixed(Batch {
        source_updated_at: now,
        source_count,
        filings,
        left_out: vec![],
        unknown_values: vec![],
    });
    let done = job::run(
        &source,
        &Replay::default(),
        &options,
        now,
        &mut Report::default(),
    );
    (done, options.out.exists())
}

fn open_filing() -> Filing {
    let mut filing = common::filing(MRI);
    filing.status = Status::Open(StageLabel::UnderStateReview);
    filing
}

#[test]
fn a_batch_that_does_not_add_up_is_refused() {
    let (done, left) = run_batch("short", vec![open_filing()], 2);
    assert_eq!(
        done,
        Err(Refusal::CountMismatch {
            counted: 2,
            accounted: 1
        })
    );
    assert!(!left);
}

#[test]
fn a_result_that_breaks_the_contract_is_refused() {
    let mut filing = open_filing();
    filing.facility = " ".into();
    let (done, left) = run_batch("contract", vec![filing], 1);
    assert!(matches!(done, Err(Refusal::Contract(_))), "{done:?}");
    assert!(!left);
}
