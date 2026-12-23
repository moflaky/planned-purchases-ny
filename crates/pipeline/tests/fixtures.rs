//! Every labeled filing in A, B and C is sorted as labeled, with and without
//! the state's application type.

mod common;

use common::{repo, rules};
use pp_core::Decision;
use pp_pipeline::labels::{self, Match};

#[test]
fn every_fixture_is_sorted_as_labeled() {
    let rules = rules();
    let application_types = repo("fixtures/labels/application-types.json");
    for (name, total, matching) in [
        ("a", 52, Match::Includes),
        ("b", 23, Match::Exact),
        ("c", 54, Match::Exact),
    ] {
        let path = repo(&format!("fixtures/labels/{name}.json"));
        for types in [None, Some(application_types.as_path())] {
            let set = labels::read(&path, types).unwrap();
            assert_eq!(set.matching, matching);
            let score = labels::score(&rules, set.matching, &set.cases);
            let wrong: Vec<_> = score.wrong.iter().map(|w| (&w.id, &w.got)).collect();
            assert!(wrong.is_empty(), "{name}, {types:?}: {wrong:#?}");
            assert_eq!(score.right_types, total);
            // Review also leaves a filing unlisted, but B is the set the rules
            // must be sure about.
            if name == "b" {
                for case in &set.cases {
                    let got = rules.sort(&case.filing);
                    assert!(
                        matches!(got, Decision::NotRelevant { .. }),
                        "{}, {types:?}: {got:?}",
                        case.filing.id
                    );
                }
            }
        }
    }
}

#[test]
fn the_application_types_reach_every_fixture() {
    let application_types = repo("fixtures/labels/application-types.json");
    for name in ["a", "b", "c"] {
        let path = repo(&format!("fixtures/labels/{name}.json"));
        let set = labels::read(&path, Some(&application_types)).unwrap();
        let ownership = set
            .cases
            .iter()
            .filter(|case| case.filing.application.ownership_change)
            .count();
        // As counted in the state's data on 2026-12-22.
        assert_eq!(
            ownership,
            [("a", 0), ("b", 21), ("c", 2)]
                .iter()
                .find(|c| c.0 == name)
                .unwrap()
                .1
        );
    }
}

#[test]
fn every_listed_fixture_has_a_title() {
    let rules = rules();
    for name in ["a", "c"] {
        let path = repo(&format!("fixtures/labels/{name}.json"));
        for case in labels::read(&path, None).unwrap().cases {
            if let Decision::Listed { title, .. } = rules.sort(&case.filing) {
                assert!(!title.trim().is_empty(), "{}", case.filing.id);
            }
        }
    }
}

#[test]
fn the_type_list_is_the_one_the_page_was_built_on() {
    let sample = std::fs::read_to_string(repo("fixtures/projects.sample.json")).unwrap();
    let sample: pp_core::ProjectsFile = serde_json::from_str(&sample).unwrap();
    assert_eq!(rules().equipment_types(), sample.equipment_types);
}
