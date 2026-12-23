//! The last good run is the `projects.json` the live site serves now, so the
//! job needs no database and no commit to remember what it published.

use std::fs;
use std::io::ErrorKind;

use pp_core::{SCHEMA_VERSION, UtcTimestamp};
use pp_source_ny::{Http, HttpError};
use serde::Deserialize;

/// Only what the comparison needs. Other fields are ignored on purpose, so that
/// a later change to the contract can still read the file published before it.
#[derive(Deserialize)]
struct Published {
    schema_version: u32,
    #[allow(dead_code)] // Its presence shows this is one of our files.
    generated_at: UtcTimestamp,
    projects: Vec<serde::de::IgnoredAny>,
}

/// How many projects the last good file lists. `location` is a URL or a path.
///
/// `Ok(None)` means there is definitely no such file: the server answered 404,
/// or the path does not exist. Anything less certain is an `Err`.
pub fn listed(location: &str, http: &impl Http) -> Result<Option<usize>, String> {
    let text = if location.contains("://") {
        match http.get(location, &[]) {
            Err(HttpError::Status(404)) => return Ok(None),
            reply => reply.map_err(|cause| cause.to_string())?,
        }
    } else {
        match fs::read_to_string(location) {
            Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(None),
            read => read.map_err(|cause| cause.to_string())?,
        }
    };
    let file: Published =
        serde_json::from_str(&text).map_err(|cause| format!("not a projects.json: {cause}"))?;
    if !(1..=SCHEMA_VERSION).contains(&file.schema_version) {
        return Err(format!("unknown schema_version {}", file.schema_version));
    }
    Ok(Some(file.projects.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Answer(Result<&'static str, HttpError>);

    impl Http for Answer {
        fn get(&self, _: &str, _: &[(&str, &str)]) -> Result<String, HttpError> {
            self.0.clone().map(str::to_string)
        }
    }

    fn from_site(reply: Result<&'static str, HttpError>) -> Result<Option<usize>, String> {
        listed("https://site.invalid/projects.json", &Answer(reply))
    }

    #[test]
    fn a_404_is_the_only_reply_that_means_there_is_no_file() {
        assert_eq!(from_site(Err(HttpError::Status(404))), Ok(None));
        for error in [
            HttpError::Status(403),
            HttpError::Status(500),
            HttpError::Status(503),
            HttpError::Network("timed out".into()),
            HttpError::Other("bad certificate".into()),
        ] {
            assert!(from_site(Err(error.clone())).is_err(), "{error}");
        }
    }

    #[test]
    fn a_reply_that_is_not_our_file_is_refused() {
        for text in [
            "",
            "<html>Not found</html>",
            "{}",
            r#"{"projects":[]}"#,
            r#"{"schema_version":2,"generated_at":"2026-01-02T00:00:00Z","projects":[]}"#,
            r#"{"schema_version":1,"generated_at":"2026-01-02T00:00:00Z","projects":[{"#,
        ] {
            assert!(from_site(Ok(text)).is_err(), "{text}");
        }
    }

    #[test]
    fn the_listed_projects_are_counted_whatever_else_the_file_holds() {
        let text = r#"{"schema_version":1,"generated_at":"2026-01-02T00:00:00Z",
            "added_later":true,"projects":[{},{"a":1}]}"#;
        assert_eq!(from_site(Ok(text)), Ok(Some(2)));
    }
}
