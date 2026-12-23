//! Checks on the labeled filings in `fixtures/labels/`, before any rule reads them.
//!
//! These guard the test set itself: a lost filing, a mistyped type id or a
//! "signed" set with a gap would make a later score wrong without failing it.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

const TYPE_IDS: [&str; 5] = [
    "ct-pet",
    "mri",
    "procedure-rooms",
    "cancer-treatment",
    "beds",
];

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/labels")
        .join(name)
}

fn load(name: &str) -> Value {
    let text = fs::read_to_string(path(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Every set in the repo. `holdout.json` arrives only after the rules are frozen.
fn sets() -> Vec<(&'static str, Value)> {
    let mut sets: Vec<_> = ["a.json", "b.json", "c.json"]
        .into_iter()
        .map(|name| (name, load(name)))
        .collect();
    if path("holdout.json").exists() {
        sets.push(("holdout.json", load("holdout.json")));
    }
    sets
}

fn filings(set: &Value) -> &[Value] {
    set["filings"].as_array().expect("filings is a list")
}

fn text<'a>(filing: &'a Value, field: &str) -> &'a str {
    filing[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not text in {filing}"))
}

#[test]
fn spec_sets_have_the_counts_and_labels_of_the_spec() {
    let a = load("a.json");
    assert_eq!(filings(&a).len(), 52);
    let mut by_type = BTreeMap::new();
    for filing in filings(&a) {
        let label = filing["label"].as_array().expect("A is fully labeled");
        assert_eq!(label.len(), 1, "A names one required type: {filing}");
        *by_type.entry(label[0].as_str().unwrap()).or_insert(0) += 1;
    }
    let expected = BTreeMap::from([
        ("ct-pet", 10),
        ("mri", 6),
        ("procedure-rooms", 13),
        ("cancer-treatment", 4),
        ("beds", 19),
    ]);
    assert_eq!(by_type, expected);

    let b = load("b.json");
    assert_eq!(filings(&b).len(), 23);
    for filing in filings(&b) {
        assert_eq!(filing["label"], Value::Array(vec![]), "{filing}");
    }

    assert_eq!(filings(&load("c.json")).len(), 54);
}

#[test]
fn no_filing_is_in_two_sets_or_in_one_set_twice() {
    let mut seen = HashSet::new();
    for (name, set) in sets() {
        for filing in filings(&set) {
            let id = text(filing, "id").to_owned();
            assert!(seen.insert(id.clone()), "{id} appears again in {name}");
        }
    }
}

#[test]
fn every_filing_has_its_fields_and_only_known_type_ids() {
    for (name, set) in sets() {
        for filing in filings(&set) {
            for field in ["id", "received_on", "facility", "status"] {
                assert!(!text(filing, field).trim().is_empty(), "{name}: {filing}");
            }
            assert!(
                filing["cost"].is_string() || filing["cost"].is_null(),
                "{name}: {filing}"
            );
            let blank = text(filing, "description").trim().is_empty();
            let marked = filing["blank_description"] == Value::Bool(true);
            assert_eq!(
                blank, marked,
                "{name}: blank description mark is wrong: {filing}"
            );

            match &filing["label"] {
                Value::Null => {}
                Value::String(s) => assert_eq!(s, "unsure", "{name}: {filing}"),
                Value::Array(types) => {
                    let mut unique = HashSet::new();
                    for id in types {
                        let id = id.as_str().expect("a type id is text");
                        assert!(TYPE_IDS.contains(&id), "{name}: unknown type {id}");
                        assert!(unique.insert(id), "{name}: repeated type {id}");
                    }
                }
                other => panic!("{name}: unexpected label {other}"),
            }
        }
    }
}

#[test]
fn a_set_that_is_not_waiting_for_the_owner_has_every_label() {
    for (name, set) in sets() {
        match text(&set, "state") {
            "awaiting owner" => {}
            "from spec" | "signed" => {
                for filing in filings(&set) {
                    // "unsure" and null are both missing answers.
                    assert!(filing["label"].is_array(), "{name}: {filing}");
                }
            }
            other => panic!("{name}: unknown state {other}"),
        }
    }
}

#[test]
fn a_committed_holdout_is_signed_and_complete() {
    if !path("holdout.json").exists() {
        return;
    }
    let set = load("holdout.json");
    assert_eq!(text(&set, "state"), "signed");
    let count = |group| {
        filings(&set)
            .iter()
            .filter(|f| text(f, "group") == group)
            .count()
    };
    assert_eq!((count("sample"), count("unscored")), (100, 30));
}
