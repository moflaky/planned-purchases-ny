//! The wording that is easy to get wrong, one case each, against the real
//! rules in `config/`.

mod common;

use common::{filing, rules};
use pp_core::{Decision, Doubt, Exclusion, RuleSet};

fn types(rules: &RuleSet, description: &str) -> Vec<String> {
    match rules.sort(&filing(description)) {
        Decision::Listed { types, .. } => types,
        _ => Vec::new(),
    }
}

fn title(rules: &RuleSet, description: &str) -> String {
    match rules.sort(&filing(description)) {
        Decision::Listed { title, .. } => title,
        other => panic!("{description}: {other:?}"),
    }
}

#[test]
fn a_new_operator_is_excluded_with_or_without_the() {
    let rules = rules();
    for text in [
        "Establish Example LLC as the new operator of a 46-bed facility and construct a new unit",
        "Establish Example LLC as new operator of a 46-bed facility",
    ] {
        assert!(
            matches!(
                rules.sort(&filing(text)),
                Decision::NotRelevant {
                    reason: Exclusion::OwnershipChange,
                    ..
                }
            ),
            "{text}"
        );
    }
    let build = "Establish and construct a 300-bed Residential Health Care Facility";
    assert_eq!(types(&rules, build), ["beds"]);
}

#[test]
fn the_application_type_alone_can_show_an_ownership_change() {
    let mut sample = filing("Install a new CT scanner");
    sample.application.ownership_change = true;
    assert!(matches!(
        rules().sort(&sample),
        Decision::NotRelevant {
            reason: Exclusion::OwnershipChange,
            ..
        }
    ));
}

#[test]
fn a_removal_covers_only_what_it_names() {
    let rules = rules();
    let mixed = "Decertify 10 beds, relocate 20 beds and renovate";
    assert_eq!(types(&rules, mixed), ["beds"]);
    let swap = "Decertify the linear accelerator and install a new CT scanner";
    assert_eq!(types(&rules, swap), ["ct-pet"]);
    for only in [
        "Decertify 160 RHCF beds",
        "Remove the MRI and decertify 4 beds",
    ] {
        assert!(
            matches!(
                rules.sort(&filing(only)),
                Decision::NotRelevant {
                    reason: Exclusion::RemovalsOnly,
                    ..
                }
            ),
            "{only}"
        );
    }
}

#[test]
fn beds_need_more_than_a_change_of_use() {
    let rules = rules();
    let change = "Convert 6 Maternity beds to Medical/Surgical beds, with no change in total beds";
    assert!(matches!(
        rules.sort(&filing(change)),
        Decision::NotRelevant {
            reason: Exclusion::NoRealChange,
            ..
        }
    ));
    let built = "Convert 6 Maternity beds to Medical/Surgical beds and renovate the unit";
    assert_eq!(types(&rules, built), ["beds"]);
    let on_paper = "Certify 12 beds via an intra-network bed transfer";
    assert!(types(&rules, on_paper).is_empty());
}

#[test]
fn glued_words_are_found_and_words_are_not_found_inside_others() {
    let rules = rules();
    assert_eq!(types(&rules, "Construct an MRIsuite"), ["mri"]);
    let glued = "Certify services andRadiology - Therapeutic O/P";
    assert_eq!(types(&rules, glued), ["cancer-treatment"]);
    for text in [
        "Install new ACTION PETITION boards",
        "Construct a new doctor office",
    ] {
        assert!(types(&rules, text).is_empty(), "{text}");
    }
}

#[test]
fn what_cannot_be_placed_goes_to_review() {
    let rules = rules();
    for (text, expected) in [
        ("", Doubt::BlankDescription),
        ("Construct a new 5-story tower", Doubt::BigProject),
        (
            "Perform renovations to modernize the facility",
            Doubt::BigProject,
        ),
        ("Install a new scanner", Doubt::UncertainType),
        ("Install new equipment", Doubt::UnnamedEquipment),
    ] {
        let got = rules.sort(&filing(text));
        assert!(
            matches!(got, Decision::Review { reason, .. } if reason == expected),
            "{text:?}: {got:?}"
        );
    }
}

#[test]
fn a_clear_non_match_does_not_go_to_review() {
    let rules = rules();
    for text in [
        "Certify 8 additional chronic renal dialysis stations",
        "Install an ultrasound machine",
        "Certify a new hospital extension clinic at 10 Example Road",
        "Perform renovations to create an endoscopy prep area",
    ] {
        let got = rules.sort(&filing(text));
        assert!(
            matches!(got, Decision::NotRelevant { .. }),
            "{text}: {got:?}"
        );
    }
}

#[test]
fn a_title_claims_no_more_than_the_filing() {
    let rules = rules();
    for (text, expected) in [
        (
            "Install a new CT scanner to replace the old one",
            "Replacement CT scanner",
        ),
        (
            "Replace the existing linear accelerator",
            "Replacement linear accelerator",
        ),
        ("Install a new CT scanner", "New CT scanner"),
        (
            "Replace flooring in the CT room",
            "Replace flooring in the CT room",
        ),
        (
            "Certify a therapy service and convert two beds, then renovate",
            "Certify a therapy service and convert two beds, then renovate",
        ),
    ] {
        assert_eq!(title(&rules, text), expected, "{text}");
    }
}
