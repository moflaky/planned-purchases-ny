//! Fetching: metadata, a count, then pages of rows, checked against each other.

use std::collections::HashSet;
use std::fmt;
use std::thread;
use std::time::Duration;

use pp_core::{Batch, Date, LeftOut, Source, UtcTimestamp};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use time::format_description::well_known::Rfc3339;

use crate::http::{Http, HttpError, UreqHttp};
use crate::normalize::{FIELDS, Row, normalize};

const ROWS_URL: &str = "https://health.data.ny.gov/resource/h343-jwie.json";
const METADATA_URL: &str = "https://health.data.ny.gov/api/views/h343-jwie.json";
const RETRIES: u32 = 3;

/// New York's filings, read over `H`.
pub struct NewYork<H = UreqHttp> {
    http: H,
    /// The service returns 1,000 rows unless told otherwise, so always say.
    page_size: usize,
    /// The wait before the first retry. It doubles each time.
    retry_delay: Duration,
}

impl NewYork {
    pub fn new() -> Self {
        Self::with_http(UreqHttp::default())
    }
}

impl Default for NewYork {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum Error {
    Http(HttpError),
    /// A reply was not the JSON expected.
    Decode(serde_json::Error),
    /// The metadata's update time is not a representable moment.
    BadUpdateTime(i64),
    /// A row has no project number, so it cannot be tracked.
    MissingId,
    DuplicateId(String),
    CountMismatch {
        expected: usize,
        received: usize,
    },
    /// The state updated the dataset between the first page and the last.
    ChangedDuringFetch,
}

impl Error {
    /// Whether the data may simply have moved under us, so that reading it
    /// again from the start could succeed.
    fn may_be_mid_update(&self) -> bool {
        matches!(
            self,
            Self::DuplicateId(_) | Self::CountMismatch { .. } | Self::ChangedDuringFetch
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(cause) => write!(f, "{cause}"),
            Self::Decode(cause) => write!(f, "unexpected reply: {cause}"),
            Self::BadUpdateTime(seconds) => write!(f, "update time {seconds} is out of range"),
            Self::MissingId => write!(f, "a row has no con_project_number"),
            Self::DuplicateId(id) => write!(f, "project {id} was returned twice"),
            Self::CountMismatch { expected, received } => {
                write!(f, "the state counts {expected} rows but sent {received}")
            }
            Self::ChangedDuringFetch => write!(f, "the dataset changed during the fetch"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(cause) => Some(cause),
            Self::Decode(cause) => Some(cause),
            _ => None,
        }
    }
}

// These two let `?` turn a lower-level error into this one.
impl From<HttpError> for Error {
    fn from(cause: HttpError) -> Self {
        Self::Http(cause)
    }
}

impl From<serde_json::Error> for Error {
    fn from(cause: serde_json::Error) -> Self {
        Self::Decode(cause)
    }
}

#[derive(Deserialize)]
struct Metadata {
    /// Seconds since 1970 when the rows last changed. The neighbouring
    /// `viewLastModified` also moves when only the description is edited.
    #[serde(rename = "rowsUpdatedAt")]
    rows_updated_at: i64,
}

#[derive(Deserialize)]
struct Count {
    /// The service sends numbers as text.
    count: String,
}

impl<H: Http> NewYork<H> {
    pub fn with_http(http: H) -> Self {
        Self {
            http,
            page_size: 500,
            retry_delay: Duration::from_secs(2),
        }
    }

    /// One GET, retried while the failure looks temporary, decoded as JSON.
    fn get<T: DeserializeOwned>(&self, url: &str, query: &[(&str, &str)]) -> Result<T, Error> {
        let mut delay = self.retry_delay;
        for _ in 0..RETRIES {
            match self.http.get(url, query) {
                Err(error) if error.is_transient() => {
                    thread::sleep(delay);
                    delay *= 2;
                }
                reply => return Ok(serde_json::from_str(&reply?)?),
            }
        }
        // The last attempt: whatever it returns is the answer.
        Ok(serde_json::from_str(&self.http.get(url, query)?)?)
    }

    fn rows_updated_at(&self) -> Result<i64, Error> {
        let metadata: Metadata = self.get(METADATA_URL, &[])?;
        Ok(metadata.rows_updated_at)
    }

    fn count(&self, filter: &str) -> Result<usize, Error> {
        let query = [("$select", "count(*) AS count"), ("$where", filter)];
        let reply: Vec<Count> = self.get(ROWS_URL, &query)?;
        let text = reply.first().map_or("", |row| &row.count);
        // An empty or odd reply must not read as "no filings".
        text.parse()
            .map_err(|_| Error::Decode(serde::de::Error::custom(format!("bad count {text:?}"))))
    }

    fn all_rows(&self, filter: &str, expected: usize) -> Result<Vec<Row>, Error> {
        let limit = self.page_size.to_string();
        let mut rows = Vec::new();
        loop {
            let offset = rows.len().to_string();
            let query = [
                ("$select", FIELDS),
                ("$where", filter),
                // Without a fixed order, pages can overlap or skip rows.
                ("$order", "con_project_number"),
                ("$limit", &limit),
                ("$offset", &offset),
            ];
            let page: Vec<Row> = self.get(ROWS_URL, &query)?;
            let last = page.len() < self.page_size;
            rows.extend(page);
            // A service that ignored `$offset` would send full pages forever.
            if rows.len() > expected {
                return Err(Error::CountMismatch {
                    expected,
                    received: rows.len(),
                });
            }
            if last {
                return Ok(rows);
            }
        }
    }

    /// One pass over the window. Returns a batch only if it is whole.
    fn read_window(&self, since: Date) -> Result<Batch, Error> {
        let filter = format!("application_received_date >= '{since}'");
        let updated = self.rows_updated_at()?;
        let source_count = self.count(&filter)?;
        let rows = self.all_rows(&filter, source_count)?;

        let mut seen = HashSet::new();
        for row in &rows {
            let id = row.con_project_number.trim();
            if id.is_empty() {
                return Err(Error::MissingId);
            }
            if !seen.insert(id) {
                return Err(Error::DuplicateId(id.to_string()));
            }
        }
        if rows.len() != source_count {
            return Err(Error::CountMismatch {
                expected: source_count,
                received: rows.len(),
            });
        }
        // Equal counts can hide one row added and another removed.
        if self.rows_updated_at()? != updated {
            return Err(Error::ChangedDuringFetch);
        }

        let mut batch = Batch {
            source_updated_at: timestamp(updated)?,
            source_count,
            filings: Vec::with_capacity(rows.len()),
            left_out: Vec::new(),
            unknown_values: Vec::new(),
        };
        for row in rows {
            let id = row.con_project_number.trim().to_string();
            match normalize(row, &mut batch.unknown_values) {
                Ok(filing) => batch.filings.push(filing),
                Err(reason) => batch.left_out.push(LeftOut { id, reason }),
            }
        }
        Ok(batch)
    }
}

impl<H: Http> Source for NewYork<H> {
    type Error = Error;

    fn fetch(&self, since: Date) -> Result<Batch, Error> {
        match self.read_window(since) {
            Err(error) if error.may_be_mid_update() => self.read_window(since),
            result => result,
        }
    }
}

fn timestamp(seconds: i64) -> Result<UtcTimestamp, Error> {
    time::OffsetDateTime::from_unix_timestamp(seconds)
        .ok()
        .and_then(|moment| moment.format(&Rfc3339).ok())
        .and_then(|text| UtcTimestamp::try_from(text).ok())
        .ok_or(Error::BadUpdateTime(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    type Reply = Result<String, HttpError>;

    /// Answers requests from a fixed script and records what was asked.
    struct Canned {
        replies: RefCell<VecDeque<Reply>>,
        asked: RefCell<Vec<String>>,
    }

    impl Http for Canned {
        fn get(&self, url: &str, query: &[(&str, &str)]) -> Reply {
            let query: Vec<String> = query.iter().map(|(k, v)| format!("{k}={v}")).collect();
            self.asked
                .borrow_mut()
                .push(format!("{url}?{}", query.join("&")));
            let reply = self.replies.borrow_mut().pop_front();
            reply.expect("more requests than the script has replies")
        }
    }

    fn source(replies: impl IntoIterator<Item = Reply>) -> NewYork<Canned> {
        NewYork {
            http: Canned {
                replies: RefCell::new(replies.into_iter().collect()),
                asked: RefCell::default(),
            },
            page_size: 2,
            retry_delay: Duration::ZERO,
        }
    }

    fn updated(seconds: i64) -> Reply {
        Ok(format!(r#"{{"rowsUpdatedAt":{seconds},"name":"ignored"}}"#))
    }

    fn count(n: usize) -> Reply {
        Ok(format!(r#"[{{"count":"{n}"}}]"#))
    }

    fn page(ids: &[&str]) -> Reply {
        let rows: Vec<String> = ids
            .iter()
            .map(|id| {
                format!(
                    r#"{{"con_project_number":"{id}","facility_name":"A Hospital",
                    "application_received_date":"2025-01-02T00:00:00.000",
                    "project_status":"Under Review",
                    "project_status_date":"2025-07-24T00:00:00.000"}}"#
                )
            })
            .collect();
        Ok(format!("[{}]", rows.join(",")))
    }

    /// The replies of one whole, consistent pass.
    fn pass(total: usize, pages: &[&[&str]]) -> Vec<Reply> {
        let mut replies = vec![updated(1_797_945_064), count(total)];
        replies.extend(pages.iter().map(|ids| page(ids)));
        replies.push(updated(1_797_945_064));
        replies
    }

    fn since() -> Date {
        Date::try_from("2025-01-01".to_string()).unwrap()
    }

    #[test]
    fn pages_are_asked_for_explicitly_until_a_short_one() {
        let ny = source(pass(3, &[&["1", "2"], &["3"]]));
        let batch = ny.fetch(since()).unwrap();
        assert_eq!(batch.source_count, 3);
        assert_eq!(batch.filings.len(), 3);
        assert_eq!(batch.source_updated_at.to_string(), "2026-12-22T13:11:04Z");
        let asked = ny.http.asked.borrow();
        let filter = "$where=application_received_date >= '2025-01-01'";
        assert!(asked[1].contains("count(*)") && asked[1].contains(filter));
        for (request, offset) in [(&asked[2], 0), (&asked[3], 2)] {
            assert!(request.contains(filter), "{request}");
            assert!(request.contains("$order=con_project_number"), "{request}");
            assert!(
                request.ends_with(&format!("$limit=2&$offset={offset}")),
                "{request}"
            );
        }
    }

    #[test]
    fn a_full_last_page_is_followed_by_an_empty_one() {
        let ny = source(pass(2, &[&["1", "2"], &[]]));
        assert_eq!(ny.fetch(since()).unwrap().filings.len(), 2);
    }

    #[test]
    fn a_count_mismatch_is_refetched_once() {
        let mut replies = pass(3, &[&["1"]]);
        replies.pop(); // a mismatch stops before the second metadata read
        replies.extend(pass(1, &[&["1"]]));
        assert_eq!(source(replies).fetch(since()).unwrap().source_count, 1);
    }

    #[test]
    fn a_second_count_mismatch_fails_instead_of_returning_part() {
        let short = || vec![updated(1), count(3), page(&["1"])];
        let ny = source(short().into_iter().chain(short()));
        assert!(matches!(
            ny.fetch(since()),
            Err(Error::CountMismatch {
                expected: 3,
                received: 1
            })
        ));
    }

    #[test]
    fn an_id_repeated_across_pages_is_an_error() {
        let twice = || vec![updated(1), count(3), page(&["1", "2"]), page(&["2"])];
        let ny = source(twice().into_iter().chain(twice()));
        assert!(matches!(ny.fetch(since()), Err(Error::DuplicateId(id)) if id == "2"));
    }

    #[test]
    fn an_update_during_the_fetch_is_noticed() {
        let moved = || vec![updated(1), count(1), page(&["1"]), updated(2)];
        let ny = source(moved().into_iter().chain(moved()));
        assert!(matches!(ny.fetch(since()), Err(Error::ChangedDuringFetch)));
    }

    #[test]
    fn paging_stops_when_more_rows_arrive_than_were_counted() {
        // The same full page again and again, as if `$offset` were ignored.
        let stuck = || vec![updated(1), count(3), page(&["1", "2"]), page(&["1", "2"])];
        let ny = source(stuck().into_iter().chain(stuck()));
        assert!(matches!(
            ny.fetch(since()),
            Err(Error::CountMismatch {
                expected: 3,
                received: 4
            })
        ));
    }

    #[test]
    fn a_repeated_id_is_refetched_once() {
        let mut replies = vec![updated(1), count(3), page(&["1", "2"]), page(&["2"])];
        replies.extend(pass(3, &[&["1", "2"], &["3"]]));
        assert_eq!(source(replies).fetch(since()).unwrap().filings.len(), 3);
    }

    #[test]
    fn an_update_during_the_fetch_is_refetched_once() {
        let mut replies = vec![updated(1), count(1), page(&["1"]), updated(2)];
        replies.extend(pass(1, &[&["1"]]));
        assert_eq!(source(replies).fetch(since()).unwrap().filings.len(), 1);
    }

    #[test]
    fn a_row_without_an_id_fails_without_a_refetch() {
        let ny = source([updated(1), count(1), page(&[" "])]);
        assert!(matches!(ny.fetch(since()), Err(Error::MissingId)));
    }

    #[test]
    fn temporary_failures_are_retried() {
        let mut replies = vec![
            Err(HttpError::Status(503)),
            Err(HttpError::Status(429)),
            Err(HttpError::Network("reset".into())),
        ];
        replies.extend(pass(1, &[&["1"]]));
        assert!(source(replies).fetch(since()).is_ok());
    }

    #[test]
    fn retries_run_out() {
        let ny = source(std::iter::repeat_n(Err(HttpError::Status(500)), 4));
        assert!(matches!(
            ny.fetch(since()),
            Err(Error::Http(HttpError::Status(500)))
        ));
        assert_eq!(ny.http.asked.borrow().len(), 4);
    }

    #[test]
    fn other_failures_are_not_retried() {
        let ny = source([Err(HttpError::Status(400))]);
        assert!(ny.fetch(since()).is_err());
        assert_eq!(ny.http.asked.borrow().len(), 1);
    }

    #[test]
    fn a_reply_that_is_not_the_expected_json_fails() {
        for reply in ["<html>maintenance</html>", "{}"] {
            let ny = source([Ok(reply.to_string())]);
            assert!(
                matches!(ny.fetch(since()), Err(Error::Decode(_))),
                "{reply}"
            );
        }
        let empty_count = source([updated(1), Ok("[]".into())]);
        assert!(matches!(empty_count.fetch(since()), Err(Error::Decode(_))));
    }

    #[test]
    fn left_out_filings_still_add_up_to_the_count() {
        let rows = r#"[{"con_project_number":"9","facility_name":"A Hospital"}]"#;
        let ny = source([updated(1), count(1), Ok(rows.into()), updated(1)]);
        let batch = ny.fetch(since()).unwrap();
        assert_eq!(
            batch.filings.len() + batch.left_out.len(),
            batch.source_count
        );
        assert_eq!(batch.left_out[0].id, "9");
    }
}
