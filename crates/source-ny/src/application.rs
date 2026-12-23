//! The state's application type, in terms the sorting rules understand.

use pp_core::Application;

/// Reads `submission_type_s`, which holds one type or several, separated by
/// commas. A type this does not know sets nothing: the description still decides.
pub(crate) fn read_application(text: &str) -> Application {
    let mut application = Application::default();
    for kind in text.split(',').map(str::trim) {
        // Covers "Establishment - Change in Ownership", the same "with
        // Construction", home care agencies, and the transfer notices.
        application.ownership_change |=
            kind.contains("Change in Ownership") || kind.contains("Transfer of Ownership");
        application.filed_as_equipment |= kind == "Application - Limited Review - Equipment";
    }
    application
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values seen on filings received since 2025, as of 2026-12-22.
    #[test]
    fn every_kind_of_ownership_change_is_recognized() {
        for text in [
            "Notice - Transfer of Ownership Interest",
            "Application - Full Review - Establishment - Change in Ownership",
            "Application - Full Review - Establishment - Change in Ownership with Construction",
            "Application - Licensed Home Care Services Agency - Change in Ownership",
        ] {
            assert!(read_application(text).ownership_change, "{text}");
        }
    }

    #[test]
    fn other_kinds_are_not_ownership_changes() {
        for text in [
            "",
            "Application - Administrative Review",
            "Application - Full Review - Construction (Non-Establishment)",
            "Application - Full Review - Establishment - New Facility or Agency",
            "Application - Full Review - Establishment - New Facility or Agency with Construction",
            "Application - Licensed Home Care Services Agency - New Agency",
            "Application - Limited Review - Minor Construction",
        ] {
            assert_eq!(read_application(text), Application::default(), "{text}");
        }
    }

    #[test]
    fn one_of_several_types_is_enough() {
        let several = "Application - Limited Review - Minor Construction,\
                       Application - Limited Review - Equipment";
        assert!(read_application(several).filed_as_equipment);
    }
}
