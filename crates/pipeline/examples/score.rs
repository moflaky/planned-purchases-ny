//! Scores the rules in `config/` against a label file.
//!
//! `cargo run -p pp-pipeline --example score -- <labels.json> [<application-types.json>] [--details]`
//!
//! Prints numbers only unless `--details` is given, so that a held-out set can
//! be scored without reading it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pp_core::Decision;
use pp_pipeline::config;
use pp_pipeline::labels::{self, Case, Match, Score};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let (details, paths): (Vec<_>, Vec<_>) =
        std::env::args().skip(1).partition(|a| a == "--details");
    let [label_path, rest @ ..] = paths.as_slice() else {
        return Err("usage: score <labels.json> [<application-types.json>] [--details]".into());
    };
    let config_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../config");
    let rules = config::load(&config_dir).map_err(|e| e.to_string())?;
    let types = rest.first().map(Path::new);
    let set = labels::read(Path::new(label_path), types)?;

    // Groups are reported apart; a file without them is one group.
    let mut groups: BTreeMap<&str, Vec<&Case>> = BTreeMap::new();
    for case in &set.cases {
        groups
            .entry(case.group.as_deref().unwrap_or("all"))
            .or_default()
            .push(case);
    }
    for (group, cases) in groups {
        let score = labels::score(&rules, set.matching, cases);
        print(group, set.matching, &score);
        if !details.is_empty() {
            for wrong in &score.wrong {
                println!(
                    "  {} expected {:?}, got {}\n    {}",
                    wrong.id,
                    wrong.expected,
                    describe(&wrong.got),
                    wrong.description
                );
            }
        }
    }
    Ok(())
}

fn print(group: &str, matching: Match, s: &Score) {
    let percent = |share: Option<f64>| match share {
        Some(share) => format!("{:.1}%", share * 100.0),
        None => "none".to_string(),
    };
    println!(
        "{group}: {} filings, {} without a label",
        s.total, s.unlabeled
    );
    println!(
        "  included right {}, included wrong {}, missed {}, left out right {}",
        s.true_positives, s.false_positives, s.false_negatives, s.true_negatives
    );
    println!(
        "  precision {}, recall {}",
        percent(s.precision()),
        percent(s.recall())
    );
    let how = match matching {
        Match::Includes => "labeled types present",
        Match::Exact => "exact types",
    };
    println!("  {how} {}/{}, review {}", s.right_types, s.total, s.review);
    println!(
        "  labeled not included but sent to review {}",
        s.left_out_in_review
    );
}

fn describe(decision: &Decision) -> String {
    match decision {
        Decision::Listed { types, rules, .. } => {
            let rules: Vec<String> = rules.iter().map(ToString::to_string).collect();
            format!("listed {types:?} by {}", rules.join(", "))
        }
        Decision::NotRelevant { reason, rule } => format!("not relevant: {reason} ({rule})"),
        Decision::Review { reason, rule } => format!("review: {reason} ({rule})"),
    }
}
