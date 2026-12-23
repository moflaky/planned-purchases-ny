//! Answers the New York source's requests from filings held in memory, so that
//! made-up or recorded input is read, cleaned and typed exactly as live data is,
//! with no network.

use pp_source_ny::{Http, HttpError};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replay {
    /// When the state last changed its data, in seconds since 1970.
    #[serde(default)]
    pub rows_updated_at: i64,
    /// What the count query says. Left out, it is the number of rows.
    #[serde(default)]
    pub count: Option<usize>,
    /// Rows as the state sends them, with the state's field names.
    #[serde(default)]
    pub rows: Vec<Value>,
    /// Answer every request with this HTTP status instead.
    #[serde(default)]
    pub fail: Option<u16>,
}

impl Http for Replay {
    fn get(&self, url: &str, query: &[(&str, &str)]) -> Result<String, HttpError> {
        if let Some(status) = self.fail {
            return Err(HttpError::Status(status));
        }
        let asked = |name| query.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
        let number = |name| asked(name).and_then(|v| v.parse().ok()).unwrap_or(0);
        let reply = if url.contains("/api/views/") {
            json!({ "rowsUpdatedAt": self.rows_updated_at })
        } else if asked("$select").is_some_and(|s| s.starts_with("count(")) {
            json!([{ "count": self.count.unwrap_or(self.rows.len()).to_string() }])
        } else {
            let page = self
                .rows
                .iter()
                .skip(number("$offset"))
                .take(number("$limit"));
            Value::Array(page.cloned().collect())
        };
        Ok(reply.to_string())
    }
}
