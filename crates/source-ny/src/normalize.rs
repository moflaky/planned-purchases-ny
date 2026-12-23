//! Turns one row of the state's dataset into a [`Filing`].

use std::num::NonZeroU64;

use pp_core::{Date, Filing, LeftOutReason, Status, UnknownValue};
use serde::Deserialize;
use time::Time;
use time::macros::format_description;

use crate::application::read_application;
use crate::county::find_county;
use crate::map_status;
use crate::text::{clean_description, tidy, tidy_city};

/// The fields asked for, and no others. The state omits a field that has no
/// value, which `default` turns into empty text.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Row {
    pub con_project_number: String,
    application_received_date: String,
    facility_name: String,
    project_site_city: String,
    project_site_county_name: String,
    main_site_city: String,
    main_site_county_name: String,
    project_description: String,
    project_cost: String,
    project_status: String,
    project_status_date: String,
    /// What the filing was submitted as: one value or several, comma-separated.
    submission_type_s: String,
}

/// The `$select` list, matching the fields of [`Row`].
pub(crate) const FIELDS: &str = "con_project_number,application_received_date,facility_name,\
project_site_city,project_site_county_name,main_site_city,main_site_county_name,\
project_description,project_cost,project_status,project_status_date,submission_type_s";

/// Builds the filing, or says why it cannot be used. Values that could not be
/// read are added to `unknown`.
pub(crate) fn normalize(
    row: Row,
    unknown: &mut Vec<UnknownValue>,
) -> Result<Filing, LeftOutReason> {
    let received_on = date("application_received_date", &row.application_received_date)?;
    let status_on = date("project_status_date", &row.project_status_date)?;
    let facility = tidy(&row.facility_name);
    if facility.is_empty() {
        return Err(LeftOutReason::Missing {
            field: "facility_name",
        });
    }

    let id = row.con_project_number.trim().to_string();
    let mut report = |field, text: &str| {
        unknown.push(UnknownValue {
            id: id.clone(),
            field,
            text: text.to_string(),
        });
    };

    // City and county come from one site, never one from each.
    let project_site_given =
        !is_blank(&row.project_site_city) || !is_blank(&row.project_site_county_name);
    let (city_field, city_text, county_field, county_text) = if project_site_given {
        (
            "project_site_city",
            &row.project_site_city,
            "project_site_county_name",
            &row.project_site_county_name,
        )
    } else {
        (
            "main_site_city",
            &row.main_site_city,
            "main_site_county_name",
            &row.main_site_county_name,
        )
    };
    let city = tidy_city(city_text);
    if city.is_none() && !is_blank(city_text) {
        report(city_field, city_text);
    }
    let county = find_county(county_text).map(str::to_string);
    if county.is_none() && !is_blank(county_text) {
        report(county_field, county_text);
    }

    let cost_usd = parse_cost(&row.project_cost).unwrap_or_else(|()| {
        report("project_cost", &row.project_cost);
        None
    });
    let status = map_status(&row.project_status);
    if let Status::Unrecognized(text) = &status {
        report("project_status", text);
    }

    Ok(Filing {
        id,
        facility,
        city,
        county,
        status,
        cost_usd,
        received_on,
        status_on,
        application: read_application(&row.submission_type_s),
        description: clean_description(&row.project_description),
        original_description: row.project_description,
    })
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// The state writes dates as `2025-01-02T00:00:00.000`; only the day matters.
fn date(field: &'static str, text: &str) -> Result<Date, LeftOutReason> {
    if is_blank(text) {
        return Err(LeftOutReason::Missing { field });
    }
    let invalid = || LeftOutReason::Invalid {
        field,
        text: text.to_string(),
    };
    let (day, clock) = match text.split_once('T') {
        Some((day, clock)) => (day, Some(clock)),
        None => (text, None),
    };
    // The time is thrown away, but junk there means the value is not to be
    // trusted.
    let format = format_description!(
        version = 2,
        "[hour]:[minute]:[second][optional [.[subsecond]]]"
    );
    if clock.is_some_and(|clock| Time::parse(clock, format).is_err()) {
        return Err(invalid());
    }
    Date::try_from(day.to_string()).map_err(|_| invalid())
}

/// Whole dollars, rounding cents. Blank and zero both mean "not given"; `Err`
/// means the text is not an amount. No floating point, so no rounding surprises.
fn parse_cost(text: &str) -> Result<Option<NonZeroU64>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let (dollars, cents) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(dollars) || !digits(cents) {
        return Err(());
    }
    let dollars: u64 = dollars.parse().map_err(|_| ())?;
    let round_up = u64::from(cents.as_bytes()[0] >= b'5');
    Ok(NonZeroU64::new(dollars.saturating_add(round_up)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pp_core::StageLabel;

    /// A real row (filing 251001), with the fields tests change.
    fn row() -> Row {
        Row {
            con_project_number: "251001".into(),
            application_received_date: "2025-01-02T00:00:00.000".into(),
            facility_name: "Mount Sinai South Nassau".into(),
            project_site_city: "Oceanside".into(),
            project_site_county_name: "NASSAU".into(),
            main_site_city: "Albany".into(),
            main_site_county_name: "ALBANY".into(),
            project_description: "Certify Cardiac Surgery ? Adult".into(),
            project_cost: "1281354.0".into(),
            project_status: "Under Review".into(),
            project_status_date: "2025-07-24T00:00:00.000".into(),
            submission_type_s: "Application - Limited Review - Equipment".into(),
        }
    }

    fn read(row: Row) -> (Filing, Vec<UnknownValue>) {
        let mut unknown = Vec::new();
        let filing = normalize(row, &mut unknown).unwrap();
        (filing, unknown)
    }

    fn place(filing: &Filing) -> (Option<&str>, Option<&str>) {
        (filing.city.as_deref(), filing.county.as_deref())
    }

    #[test]
    fn a_complete_row() {
        let (filing, unknown) = read(row());
        assert_eq!(filing.id, "251001");
        assert_eq!(place(&filing), (Some("Oceanside"), Some("Nassau")));
        assert_eq!(filing.status, Status::Open(StageLabel::UnderStateReview));
        assert_eq!(filing.cost_usd, NonZeroU64::new(1_281_354));
        assert!(filing.application.filed_as_equipment);
        assert!(!filing.application.ownership_change);
        assert_eq!(filing.received_on.to_string(), "2025-01-02");
        assert_eq!(filing.status_on.to_string(), "2025-07-24");
        assert_eq!(filing.description, "Certify Cardiac Surgery - Adult");
        assert_eq!(
            filing.original_description,
            "Certify Cardiac Surgery ? Adult"
        );
        assert_eq!(unknown, []);
    }

    #[test]
    fn blank_project_site_falls_back_to_the_main_site() {
        let (filing, _) = read(Row {
            project_site_city: String::new(),
            project_site_county_name: " ".into(),
            ..row()
        });
        assert_eq!(place(&filing), (Some("Albany"), Some("Albany")));
    }

    #[test]
    fn a_half_filled_project_site_is_not_completed_from_the_main_site() {
        let (filing, _) = read(Row {
            project_site_county_name: String::new(),
            ..row()
        });
        assert_eq!(place(&filing), (Some("Oceanside"), None));
    }

    #[test]
    fn blank_main_site_county_after_the_fallback_is_none_and_not_reported() {
        let (filing, unknown) = read(Row {
            project_site_city: String::new(),
            project_site_county_name: String::new(),
            main_site_county_name: String::new(),
            ..row()
        });
        assert_eq!(place(&filing), (Some("Albany"), None));
        assert_eq!(unknown, []);
    }

    #[test]
    fn blank_and_zero_costs_are_none() {
        for text in ["", "0", "0.0", "0.4"] {
            assert_eq!(parse_cost(text), Ok(None), "{text}");
        }
        assert_eq!(parse_cost("37620.27"), Ok(NonZeroU64::new(37_620)));
        assert_eq!(parse_cost("6422674.97"), Ok(NonZeroU64::new(6_422_675)));
        assert_eq!(parse_cost("500"), Ok(NonZeroU64::new(500)));
    }

    #[test]
    fn unreadable_values_are_reported_and_the_filing_is_kept() {
        let (filing, unknown) = read(Row {
            project_site_city: "NY".into(),
            project_site_county_name: "OUT OF STATE".into(),
            project_cost: "-5".into(),
            project_status: "Fix".into(),
            ..row()
        });
        assert_eq!(place(&filing), (None, None));
        assert_eq!(filing.cost_usd, None);
        let reported: Vec<_> = unknown.iter().map(|u| (u.field, u.text.as_str())).collect();
        assert_eq!(
            reported,
            [
                ("project_site_city", "NY"),
                ("project_site_county_name", "OUT OF STATE"),
                ("project_cost", "-5"),
                ("project_status", "Fix"),
            ]
        );
    }

    #[test]
    fn a_blank_or_impossible_date_leaves_the_filing_out() {
        let blank = Row {
            project_status_date: String::new(),
            ..row()
        };
        assert_eq!(
            normalize(blank, &mut Vec::new()),
            Err(LeftOutReason::Missing {
                field: "project_status_date"
            })
        );
        let impossible = Row {
            application_received_date: "2025-02-30T00:00:00.000".into(),
            ..row()
        };
        assert_eq!(
            normalize(impossible, &mut Vec::new()),
            Err(LeftOutReason::Invalid {
                field: "application_received_date",
                text: "2025-02-30T00:00:00.000".into()
            })
        );
    }

    #[test]
    fn only_a_whole_date_or_timestamp_is_a_date() {
        for text in [
            "2025-01-02",
            "2025-01-02T00:00:00",
            "2025-01-02T00:00:00.000",
        ] {
            let day = date("d", text).map(|d| d.to_string());
            assert_eq!(day.as_deref(), Ok("2025-01-02"), "{text}");
        }
        for text in [
            "2025-01-02Tgarbage",
            "2025-01-02T",
            "2025-01-02T25:00:00.000",
            "2025-01-02T00:00:00.000 and more",
            "2025-01-02 00:00:00",
        ] {
            assert!(
                matches!(date("d", text), Err(LeftOutReason::Invalid { .. })),
                "{text}"
            );
        }
    }

    #[test]
    fn a_blank_description_is_kept_empty() {
        let (filing, _) = read(Row {
            project_description: String::new(),
            ..row()
        });
        assert_eq!(filing.description, "");
    }

    #[test]
    fn select_asks_for_exactly_the_twelve_fields() {
        let names: Vec<&str> = FIELDS.split(',').collect();
        assert_eq!(names.len(), 12);
        let all: serde_json::Map<_, _> = names
            .iter()
            .map(|name| (name.to_string(), "x".into()))
            .collect();
        let row: Row = serde_json::from_value(all.into()).unwrap();
        // Every field was filled, so each name matches one field of `Row`.
        assert!(!format!("{row:?}").contains("\"\""));
    }
}
