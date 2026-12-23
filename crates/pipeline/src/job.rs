//! One daily run: fetch, sort, check, write.
//!
//! The rule throughout is that publishing a stale site is better than
//! publishing a wrong one. Anything doubtful is a [`Refusal`]: no output file is
//! left, so there is nothing to deploy and the last good site stays up.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pp_core::{
    Batch, Date, Decision, Filing, Project, ProjectsFile, RuleSet, SCHEMA_VERSION, Source, Status,
    UtcTimestamp,
};
use pp_source_ny::Http;

use crate::report::Report;
use crate::{config, labels, last_good};

pub struct Options {
    /// The first day of the filing window.
    pub since: Date,
    pub config: PathBuf,
    /// The folder with the labeled filings the rules must still sort correctly.
    pub labels: PathBuf,
    /// The `projects.json` the site serves now: a URL or a path.
    pub last_good: String,
    pub out: PathBuf,
    /// Publish although the site has no `projects.json` yet.
    pub first_run: bool,
    /// Publish although far fewer projects are listed than before.
    pub allow_drop: bool,
}

/// Why nothing was published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Rules(String),
    Fixtures(Vec<String>),
    Fetch(String),
    CountMismatch { counted: usize, accounted: usize },
    NoFilings,
    LastGoodUnreadable(String),
    NoLastGood,
    TooFewListed { before: usize, now: usize },
    Contract(Vec<String>),
    Write(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rules(problem) => write!(f, "the sorting rules cannot be read: {problem}"),
            Self::Fixtures(wrong) => write!(
                f,
                "{} labeled filings are sorted wrongly: {}",
                wrong.len(),
                wrong.join(", ")
            ),
            Self::Fetch(problem) => write!(f, "the fetch from the state failed: {problem}"),
            Self::CountMismatch { counted, accounted } => write!(
                f,
                "the state counts {counted} filings but {accounted} are accounted for"
            ),
            Self::NoFilings => write!(f, "the state returned no filings"),
            Self::LastGoodUnreadable(problem) => write!(
                f,
                "cannot read the live projects.json, so the new one cannot be compared: {problem}"
            ),
            Self::NoLastGood => write!(
                f,
                "there is no live projects.json to compare with. \
                 If this is the first publish, run again with first_run (--first-run)"
            ),
            Self::TooFewListed { before, now } => write!(
                f,
                "listed projects fell from {before} to {now}, more than 20%. \
                 If the fall is real, run again with allow_drop (--allow-drop)"
            ),
            Self::Contract(problems) => {
                write!(f, "the result breaks the contract: {}", problems.join("; "))
            }
            Self::Write(problem) => write!(f, "cannot write the output: {problem}"),
        }
    }
}

impl std::error::Error for Refusal {}

/// Does one run. `site` reads the live file; `source` reads the state.
///
/// The report is filled as far as the run got, refused or not.
pub fn run(
    source: &impl Source,
    site: &impl Http,
    options: &Options,
    now: UtcTimestamp,
    report: &mut Report,
) -> Result<(), Refusal> {
    // Read before the old output is removed: they may be the same file.
    let before = last_good::listed(&options.last_good, site);
    remove(&options.out)?;

    let before = match before {
        Err(problem) => return Err(Refusal::LastGoodUnreadable(problem)),
        Ok(None) if !options.first_run => return Err(Refusal::NoLastGood),
        Ok(before) => before,
    };
    report.listed_before = before;

    let rules = config::load(&options.config).map_err(|e| Refusal::Rules(e.to_string()))?;
    check_fixtures(&rules, &options.labels)?;

    let batch = source
        .fetch(options.since)
        .map_err(|e| Refusal::Fetch(e.to_string()))?;
    report.fetched(&batch);
    let accounted = batch.filings.len() + batch.left_out.len();
    if accounted != batch.source_count {
        return Err(Refusal::CountMismatch {
            counted: batch.source_count,
            accounted,
        });
    }
    if batch.source_count == 0 {
        return Err(Refusal::NoFilings);
    }

    let file = sort(&rules, batch, now, report);

    if let Some(before) = before {
        let now = file.projects.len();
        if fell_too_far(before, now) && !options.allow_drop {
            return Err(Refusal::TooFewListed { before, now });
        }
    }

    file.validate()
        .map_err(|broken| Refusal::Contract(broken.iter().map(ToString::to_string).collect()))?;
    write(&options.out, &file)
}

/// Whether listed projects fell by more than 20%. In whole numbers, so that a
/// fall of exactly 20% is never rounded over the line.
fn fell_too_far(before: usize, now: usize) -> bool {
    now * 5 < before * 4
}

/// Every labeled filing must still be sorted as labeled, with and without the
/// state's application type.
fn check_fixtures(rules: &RuleSet, dir: &Path) -> Result<(), Refusal> {
    let types = dir.join("application-types.json");
    let mut wrong = Vec::new();
    for name in ["a", "b", "c"] {
        for types in [None, Some(types.as_path())] {
            let set = labels::read(&dir.join(format!("{name}.json")), types)
                .map_err(|problem| Refusal::Fixtures(vec![problem]))?;
            let score = labels::score(rules, set.matching, &set.cases);
            wrong.extend(score.wrong.into_iter().map(|w| format!("{name}:{}", w.id)));
        }
    }
    wrong.sort();
    wrong.dedup();
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(Refusal::Fixtures(wrong))
    }
}

/// Builds the file. Only the contract's fields are copied out of a filing.
fn sort(rules: &RuleSet, batch: Batch, now: UtcTimestamp, report: &mut Report) -> ProjectsFile {
    let mut projects = Vec::new();
    let mut closed_ids = Vec::new();
    for filing in batch.filings {
        match (&filing.status, rules.sort(&filing)) {
            (Status::Open(label), Decision::Listed { types, title, .. }) => {
                report.listed(&types);
                projects.push(project(filing.clone(), *label, types, title));
            }
            (Status::Open(_), Decision::Review { reason, .. }) => {
                report.open += 1;
                report.review.push((filing.id, reason.to_string()));
            }
            (Status::Open(_), Decision::NotRelevant { .. }) => report.open += 1,
            // Only a filing that could have been listed can have been saved.
            (Status::Closed, Decision::Listed { .. }) => closed_ids.push(filing.id),
            _ => {}
        }
    }
    report.closed_ids = closed_ids.len();
    ProjectsFile {
        schema_version: SCHEMA_VERSION,
        generated_at: now,
        source_updated_at: batch.source_updated_at,
        equipment_types: rules.equipment_types(),
        projects,
        closed_ids,
    }
}

fn project(
    filing: Filing,
    label: pp_core::StageLabel,
    types: Vec<String>,
    title: String,
) -> Project {
    Project {
        id: filing.id,
        title,
        types,
        facility: filing.facility,
        city: filing.city,
        county: filing.county,
        stage: label.stage(),
        stage_label: label,
        cost_usd: filing.cost_usd,
        received_on: filing.received_on,
        status_on: filing.status_on,
        description: filing.description,
    }
}

fn remove(path: &Path) -> Result<(), Refusal> {
    match fs::remove_file(path) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => {
            Err(Refusal::Write(format!("{}: {cause}", path.display())))
        }
        _ => Ok(()),
    }
}

/// Writes beside the target and then renames, so a half-written file never has
/// the real name.
fn write(out: &Path, file: &ProjectsFile) -> Result<(), Refusal> {
    let failed = |cause: std::io::Error| Refusal::Write(format!("{}: {cause}", out.display()));
    let json = serde_json::to_string(file).map_err(|e| Refusal::Write(e.to_string()))?;
    let unfinished = out.with_extension("json.part");
    fs::write(&unfinished, json).map_err(failed)?;
    fs::rename(&unfinished, out).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_at_a_fifth() {
        assert!(!fell_too_far(1000, 800));
        assert!(fell_too_far(1000, 799));
        assert!(!fell_too_far(115, 92));
        assert!(fell_too_far(115, 91));
        assert!(!fell_too_far(0, 0));
        assert!(!fell_too_far(10, 20));
    }
}
