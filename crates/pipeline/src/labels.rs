//! Labeled filings (`fixtures/labels/README.md`) and how well a rule set
//! matches them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pp_core::{Date, Decision, Filing, RuleSet, Source};
use pp_source_ny::{Http, HttpError, NewYork};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// One filing with the answer the rules should give.
#[derive(Debug, Clone)]
pub struct Case {
    pub filing: Filing,
    /// `None` when not labeled, or the labeler could not decide.
    pub label: Option<BTreeSet<String>>,
    pub group: Option<String>,
}

/// How a label is compared with the types the rules give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Match {
    /// The rules must give at least the labeled types.
    Includes,
    /// Exactly the labeled types.
    #[default]
    Exact,
}

#[derive(Debug, Clone)]
pub struct LabelSet {
    pub matching: Match,
    pub cases: Vec<Case>,
}

#[derive(Deserialize)]
struct File {
    #[serde(default, rename = "match")]
    matching: Match,
    filings: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    received_on: String,
    facility: String,
    status: String,
    cost: Option<String>,
    description: String,
    label: Value,
    group: Option<String>,
}

#[derive(Deserialize)]
struct ApplicationTypes {
    /// The state's wording for each filing id.
    application_types: BTreeMap<String, String>,
}

/// Reads a label file. With `application_types`, each filing also gets what it
/// was submitted as.
pub fn read(path: &Path, application_types: Option<&Path>) -> Result<LabelSet, String> {
    let file: File = read_json(path)?;
    let types = match application_types {
        Some(path) => read_json::<ApplicationTypes>(path)?.application_types,
        None => BTreeMap::new(),
    };

    let rows = file.filings.iter().map(|row| {
        let mut state_row = Map::new();
        let application = types.get(&row.id).map_or("", String::as_str);
        for (name, value) in [
            ("con_project_number", row.id.as_str()),
            ("application_received_date", &row.received_on),
            // Labels carry no status date, and sorting does not read it.
            ("project_status_date", &row.received_on),
            ("facility_name", &row.facility),
            ("project_status", &row.status),
            ("project_cost", row.cost.as_deref().unwrap_or("")),
            ("project_description", &row.description),
            ("submission_type_s", application),
        ] {
            state_row.insert(name.to_string(), value.into());
        }
        Value::Object(state_row)
    });
    let mut filings = through_the_source(rows.collect())
        .map_err(|problem| format!("{}: {problem}", path.display()))?;

    let cases = file.filings.into_iter().map(|row| {
        let filing = filings
            .remove(&row.id)
            .ok_or_else(|| format!("{}: {} appears twice", path.display(), row.id))?;
        Ok(Case {
            filing,
            label: label(&row.label).map_err(|problem| format!("{}: {problem}", row.id))?,
            group: row.group,
        })
    });
    Ok(LabelSet {
        matching: file.matching,
        cases: cases.collect::<Result<_, String>>()?,
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn label(value: &Value) -> Result<Option<BTreeSet<String>>, String> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) if text == "unsure" => Ok(None),
        Value::Array(types) => types
            .iter()
            .map(|t| t.as_str().map(str::to_string))
            .collect::<Option<_>>()
            .map(Some)
            .ok_or_else(|| "a type id is not text".to_string()),
        other => Err(format!("unexpected label {other}")),
    }
}

/// Answers the source's requests from rows held in memory, so that a labeled
/// description is read, cleaned and typed exactly as a live one is.
struct Replay {
    rows: Vec<Value>,
}

impl Http for Replay {
    fn get(&self, url: &str, query: &[(&str, &str)]) -> Result<String, HttpError> {
        let asked = |name| query.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
        let number = |name| asked(name).and_then(|v| v.parse().ok()).unwrap_or(0);
        let reply = if url.contains("/api/views/") {
            json!({ "rowsUpdatedAt": 0 })
        } else if asked("$select").is_some_and(|s| s.starts_with("count(")) {
            json!([{ "count": self.rows.len().to_string() }])
        } else {
            let page = self
                .rows
                .iter()
                .skip(number("$offset"))
                .take(number("$limit"));
            Value::Array(page.cloned().collect())
        };
        Ok(reply.to_string())
    }
}

fn through_the_source(rows: Vec<Value>) -> Result<BTreeMap<String, Filing>, String> {
    // The replay ignores the date, so any will do.
    let since = Date::try_from("1974-01-01".to_string()).map_err(|e| format!("{e:?}"))?;
    let batch = NewYork::with_http(Replay { rows })
        .fetch(since)
        .map_err(|e| e.to_string())?;
    if let Some(left) = batch.left_out.first() {
        return Err(format!("{} cannot be read: {:?}", left.id, left.reason));
    }
    Ok(batch
        .filings
        .into_iter()
        .map(|f| (f.id.clone(), f))
        .collect())
}

/// One filing the rules did not answer as labeled.
#[derive(Debug, Clone)]
pub struct Wrong {
    pub id: String,
    pub expected: BTreeSet<String>,
    pub got: Decision,
    pub description: String,
}

/// A filing counts as included if it has at least one type.
#[derive(Debug, Clone, Default)]
pub struct Score {
    pub total: usize,
    pub unlabeled: usize,
    /// Included and should be.
    pub true_positives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub true_negatives: usize,
    pub right_types: usize,
    /// Not listed, but left for a person.
    pub review: usize,
    /// Of those labeled as not included, how many went to review.
    pub left_out_in_review: usize,
    pub wrong: Vec<Wrong>,
}

impl Score {
    /// Of what was included, the share that belongs. `None` if nothing was.
    pub fn precision(&self) -> Option<f64> {
        share(
            self.true_positives,
            self.true_positives + self.false_positives,
        )
    }

    /// Of what belongs, the share that was included.
    pub fn recall(&self) -> Option<f64> {
        share(
            self.true_positives,
            self.true_positives + self.false_negatives,
        )
    }
}

fn share(part: usize, whole: usize) -> Option<f64> {
    (whole > 0).then(|| part as f64 / whole as f64)
}

pub fn score<'a>(
    rules: &RuleSet,
    matching: Match,
    cases: impl IntoIterator<Item = &'a Case>,
) -> Score {
    let mut score = Score::default();
    for case in cases {
        let Some(expected) = &case.label else {
            score.unlabeled += 1;
            continue;
        };
        score.total += 1;
        let got = rules.sort(&case.filing);
        let types: BTreeSet<String> = match &got {
            Decision::Listed { types, .. } => types.iter().cloned().collect(),
            _ => BTreeSet::new(),
        };
        let in_review = matches!(got, Decision::Review { .. });
        score.review += usize::from(in_review);
        score.left_out_in_review += usize::from(in_review && expected.is_empty());
        match (!expected.is_empty(), !types.is_empty()) {
            (true, true) => score.true_positives += 1,
            (false, true) => score.false_positives += 1,
            (true, false) => score.false_negatives += 1,
            (false, false) => score.true_negatives += 1,
        }
        let right = match matching {
            // Nothing is included in every list, so "not included" stays exact.
            Match::Includes if !expected.is_empty() => expected.is_subset(&types),
            _ => *expected == types,
        };
        if right {
            score.right_types += 1;
        } else {
            score.wrong.push(Wrong {
                id: case.filing.id.clone(),
                expected: expected.clone(),
                got,
                description: case.filing.description.clone(),
            });
        }
    }
    score
}
