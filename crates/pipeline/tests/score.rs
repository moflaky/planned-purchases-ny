//! The score itself, on made-up filings with wrong answers in both directions,
//! so that precision and recall cannot trade places unnoticed.

mod common;

use std::collections::BTreeSet;

use common::{filing, rules};
use pp_pipeline::labels::{self, Case, Match};

#[test]
fn precision_and_recall_count_different_mistakes() {
    let case = |description: &str, label: &[&str]| Case {
        filing: filing(description),
        label: Some(label.iter().map(|t| t.to_string()).collect::<BTreeSet<_>>()),
        group: None,
    };
    let listed = "Install a new CT scanner";
    let left_out = "Certify 8 additional chronic renal dialysis stations";
    let cases = [
        // Three included rightly, one wrongly, two missed, one of them in review.
        case(listed, &["ct-pet"]),
        case(listed, &["ct-pet"]),
        case(listed, &["ct-pet"]),
        case(listed, &[]),
        case(left_out, &["mri"]),
        case("", &["mri"]),
        case("Install new equipment", &[]),
    ];
    let score = labels::score(&rules(), Match::Exact, &cases);

    assert_eq!((score.true_positives, score.true_negatives), (3, 1));
    assert_eq!((score.false_positives, score.false_negatives), (1, 2));
    assert_eq!(score.precision(), Some(0.75));
    assert_eq!(score.recall(), Some(0.6));
    assert_eq!(score.review, 2);
    assert_eq!(score.left_out_in_review, 1);
}
