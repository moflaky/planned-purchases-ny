//! New York's status wording. It lives with this source because another state
//! will use different words for the same stages.

use pp_core::{StageLabel, Status};

/// Turns the dataset's `project_status` text into a [`Status`].
///
/// Matching is exact apart from surrounding spaces. A new spelling is reported
/// instead of guessed at.
pub fn map_status(text: &str) -> Status {
    match text.trim() {
        "Received" | "Application is Incomplete" | "Under Review" => {
            Status::Open(StageLabel::UnderStateReview)
        }
        "Contingent Approval Letter Sent" => Status::Open(StageLabel::ConditionallyApproved),
        "Awaiting Construction Start Notification from Applicant"
        | "Must Request Permission to Start Construction" => {
            Status::Open(StageLabel::ApprovedNotStarted)
        }
        "Under Construction" | "Partial Completion" => Status::Open(StageLabel::UnderConstruction),
        "Project Complete" | "Withdrawn" | "Established in Error" => Status::Closed,
        "Told To Contact Area Office" | "Told to Contact Opcert Unit" => Status::NotListed,
        other => Status::Unrecognized(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pp_core::Stage;

    #[test]
    fn every_row_of_the_stage_table() {
        use StageLabel::*;
        let open = Status::Open;
        let table = [
            ("Received", open(UnderStateReview)),
            ("Application is Incomplete", open(UnderStateReview)),
            ("Under Review", open(UnderStateReview)),
            (
                "Contingent Approval Letter Sent",
                open(ConditionallyApproved),
            ),
            (
                "Awaiting Construction Start Notification from Applicant",
                open(ApprovedNotStarted),
            ),
            (
                "Must Request Permission to Start Construction",
                open(ApprovedNotStarted),
            ),
            ("Under Construction", open(UnderConstruction)),
            ("Partial Completion", open(UnderConstruction)),
            ("Project Complete", Status::Closed),
            ("Withdrawn", Status::Closed),
            ("Established in Error", Status::Closed),
            ("Told To Contact Area Office", Status::NotListed),
            ("Told to Contact Opcert Unit", Status::NotListed),
        ];
        for (text, expected) in table {
            assert_eq!(map_status(text), expected, "{text}");
        }
    }

    #[test]
    fn a_conditional_approval_is_still_in_review() {
        let Status::Open(label) = map_status("Contingent Approval Letter Sent") else {
            panic!("expected an open status");
        };
        assert_eq!(label.stage(), Stage::Review);
    }

    #[test]
    fn anything_new_is_reported_with_its_wording() {
        for text in ["Some New Status", "under review", ""] {
            assert_eq!(map_status(text), Status::Unrecognized(text.to_string()));
        }
    }
}
