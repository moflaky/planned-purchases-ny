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

/// What decided a filing, short enough to compare.
fn outcome(rules: &RuleSet, description: &str) -> String {
    match rules.sort(&filing(description)) {
        Decision::Listed { types, .. } => types.join("+"),
        Decision::NotRelevant { reason, .. } => format!("not relevant: {reason}"),
        Decision::Review { reason, .. } => format!("review: {reason}"),
    }
}

fn check(cases: &[(&str, &str)]) {
    let rules = rules();
    for (text, expected) in cases {
        assert_eq!(outcome(&rules, text), *expected, "{text}");
    }
}

const REMOVALS_ONLY: &str = "not relevant: only removals or things left unchanged";

// Every filing below is made up, unless a comment gives its id.

#[test]
fn an_action_word_inside_a_removal_does_not_end_it() {
    check(&[
        (
            "Discontinue certification of therapeutic radiology",
            REMOVALS_ONLY,
        ),
        (
            "Decertify and remove certification for the linear accelerator",
            REMOVALS_ONLY,
        ),
    ]);
}

#[test]
fn what_is_removed_and_put_back_is_listed() {
    check(&[
        (
            "Remove the existing CT scanner and install a new one",
            "ct-pet",
        ),
        (
            "Remove existing linear accelerator, install new",
            "cancer-treatment",
        ),
        ("Decertify 10 beds and certify 10 new ones", "beds"),
        ("Remove the MRI and install a replacement", "mri"),
        // Nothing points back, so a person decides. It is never dropped.
        (
            "Remove the existing MRI and install updated technology",
            "review: may replace what it removes",
        ),
        // What is new here has a name of its own, so the removal stands.
        (
            "Remove the MRI and install a new boiler",
            "review: may replace what it removes",
        ),
        ("Remove the MRI and renovate the lobby", REMOVALS_ONLY),
        // No known action ends these removals.
        (
            "Decommission the old PET scanner and provide a new one",
            "ct-pet",
        ),
        (
            "Remove the MRI and procure a new unit",
            "review: may replace what it removes",
        ),
    ]);
}

#[test]
fn close_to_is_a_place_and_not_a_closure() {
    check(&[
        ("Construct a new room close to the ED for the MRI", "mri"),
        (
            "Construct an office in close proximity to the MRI",
            "not relevant: a passing mention or support space only",
        ),
    ]);
}

#[test]
fn what_is_supported_is_the_purchase_unless_support_space_is_built() {
    check(&[
        ("Renovate space to support a new CT scanner", "ct-pet"),
        (
            "Construct a recovery area to support the operating rooms",
            "not relevant: a passing mention or support space only",
        ),
    ]);
}

#[test]
fn capitals_mean_nothing_when_everything_is_in_capitals() {
    check(&[
        (
            "INSTALL NEW BOILER OR CHILLER",
            "review: may be one of the types",
        ),
        ("REPLACE THE CT SCANNER AND OR CHILLER", "ct-pet"),
        ("INSTALL TWO NEW MRIS", "mri"),
    ]);
}

#[test]
fn a_slip_of_the_shift_key_is_not_two_words() {
    let rules = rules();
    assert!(types(&rules, "Renovate the ORthopedic clinic").is_empty());
    assert_eq!(types(&rules, "Install a CTscanner"), ["ct-pet"]);
}

#[test]
fn a_new_specialty_with_no_construction_adds_nothing() {
    // 262047, as the state wrote it.
    let real = "Certify a second specialty, Vascular Surgery, to become a dual \
        single-specialty freestanding ambulatory surgery center, with no construction";
    check(&[
        (real, "review: a type is named with no action"),
        (
            "Certify cardiac catheterization services with no construction",
            "procedure-rooms",
        ),
    ]);
}

#[test]
fn cat_scans_are_found_however_they_are_written() {
    check(&[
        ("Install a new CAT scan", "ct-pet"),
        ("Install a new Cat Scan", "ct-pet"),
        ("Install a new cat scanner", "ct-pet"),
    ]);
}

#[test]
fn a_long_run_of_small_words_does_not_overflow() {
    let long = format!("Install a {}MRI", "new ".repeat(1000));
    check(&[(long.as_str(), "mri")]);
}

#[test]
fn a_replacement_is_never_titled_as_new() {
    let rules = rules();
    for (thing, expected) in [
        ("CT scanner", "Replacement CT scanner"),
        ("MRI", "Replacement MRI scanner"),
        ("linear accelerator", "Replacement linear accelerator"),
        ("cath lab", "Replacement catheterization lab"),
        ("hybrid operating room", "Hybrid operating room"),
    ] {
        let text = format!("Install a new {thing} replacing the existing one");
        assert_eq!(title(&rules, &text), expected, "{text}");
    }
}

#[test]
fn a_title_is_not_read_out_of_other_things() {
    let rules = rules();
    for (text, wrong) in [
        ("Install new operating room lights", "New operating room"),
        (
            "Certify 6 psychiatric beds by converting 6 medical beds and renovate",
            "Additional beds",
        ),
        (
            "Certify 4 maternity beds and renovate, with no change in total beds",
            "Additional beds",
        ),
        (
            "Renovate the emergency department and construct new patient rooms",
            "Patient room renovation",
        ),
    ] {
        assert_ne!(title(&rules, text), wrong, "{text}");
    }
}

#[test]
fn common_cases_have_short_titles() {
    let rules = rules();
    for (text, expected) in [
        (
            "Establish and construct a single-specialty ambulatory surgery center at 10 Example Road",
            "New surgery center",
        ),
        (
            "Perform renovations to relocate the Maternity Unit to the second floor",
            "Maternity unit relocation",
        ),
        (
            "Perform renovations to add two procedure rooms on the third floor",
            "New procedure rooms",
        ),
        // No template: the boilerplate goes and the rest is kept.
        (
            "Perform requisite renovations to relocate the MRI",
            "Relocate the MRI",
        ),
        // No action follows, so the opening stays.
        (
            "Perform renovations to the MRI suite",
            "Perform renovations to the MRI suite",
        ),
    ] {
        assert_eq!(title(&rules, text), expected, "{text}");
    }
}
