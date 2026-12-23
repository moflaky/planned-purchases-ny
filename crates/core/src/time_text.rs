//! Dates and timestamps that are checked once, when they are created.
//!
//! Holding a `Date` proves the text was a real calendar date, so later code
//! never has to check it again.

use std::fmt;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;

/// A calendar date written `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date(time::Date);

/// A moment written in RFC 3339 form in UTC, such as `2026-12-22T11:00:00Z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UtcTimestamp(time::OffsetDateTime);

/// The text was not a valid date or timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeTextError {
    expected: &'static str,
    found: String,
}

impl fmt::Display for TimeTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected {}, found {:?}", self.expected, self.found)
    }
}

impl std::error::Error for TimeTextError {}

impl TryFrom<String> for Date {
    type Error = TimeTextError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let format = format_description!("[year]-[month]-[day]");
        match time::Date::parse(&text, format) {
            // The length check refuses signed or oversized years.
            Ok(date) if text.len() == 10 => Ok(Self(date)),
            _ => Err(TimeTextError {
                expected: "a date as YYYY-MM-DD",
                found: text,
            }),
        }
    }
}

impl From<Date> for String {
    fn from(date: Date) -> Self {
        date.to_string()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.0.to_calendar_date();
        write!(f, "{year:04}-{:02}-{day:02}", u8::from(month))
    }
}

impl TryFrom<String> for UtcTimestamp {
    type Error = TimeTextError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match time::OffsetDateTime::parse(&text, &Rfc3339) {
            // Only the `Z` spelling of UTC, to match the published schema.
            Ok(moment) if text.ends_with('Z') && text.as_bytes().get(10) == Some(&b'T') => {
                Ok(Self(moment))
            }
            _ => Err(TimeTextError {
                expected: "an RFC 3339 time in UTC ending in Z",
                found: text,
            }),
        }
    }
}

impl From<UtcTimestamp> for String {
    fn from(timestamp: UtcTimestamp) -> Self {
        timestamp.to_string()
    }
}

impl fmt::Display for UtcTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Formatting a parsed RFC 3339 time back to RFC 3339 cannot fail.
        let text = self.0.format(&Rfc3339).map_err(|_| fmt::Error)?;
        f.write_str(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        let date = Date::try_from("2026-03-05".to_string()).unwrap();
        assert_eq!(date.to_string(), "2026-03-05");
    }

    #[test]
    fn impossible_or_loose_dates_are_refused() {
        for text in ["2026-02-30", "2026-3-5", "05/03/2026", "", "+002026-03-05"] {
            assert!(Date::try_from(text.to_string()).is_err(), "{text}");
        }
    }

    #[test]
    fn timestamps_must_be_utc() {
        let utc = UtcTimestamp::try_from("2026-12-22T11:00:00Z".to_string()).unwrap();
        assert_eq!(utc.to_string(), "2026-12-22T11:00:00Z");
        for text in [
            "2026-12-22T11:00:00-05:00",
            "2026-12-22 11:00:00Z",
            "2026-12-22",
        ] {
            assert!(UtcTimestamp::try_from(text.to_string()).is_err(), "{text}");
        }
    }
}
