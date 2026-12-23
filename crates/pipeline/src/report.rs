//! What a run tells a person, as Markdown for the job summary.
//!
//! Text from the state is untrusted. It only ever appears in an indented code
//! block, on one line, where Markdown and HTML are not read.

use std::collections::BTreeMap;
use std::fmt::Write;

use pp_core::{Batch, LeftOutReason};

/// Longer state text is cut, and longer lists are summarized.
const TEXT_LIMIT: usize = 200;
const LIST_LIMIT: usize = 200;

#[derive(Debug, Default)]
pub struct Report {
    /// Filings the state counts, and those that arrived usable.
    pub counted: usize,
    pub returned: usize,
    pub left_out: Vec<(String, String)>,
    pub unknown_values: Vec<String>,
    /// Open filings, listed or not.
    pub open: usize,
    pub listed: usize,
    pub by_type: BTreeMap<String, usize>,
    pub closed_ids: usize,
    /// Open filings left for a person: id and reason.
    pub review: Vec<(String, String)>,
    pub listed_before: Option<usize>,
}

impl Report {
    pub(crate) fn fetched(&mut self, batch: &Batch) {
        self.counted = batch.source_count;
        self.returned = batch.filings.len();
        self.left_out = batch
            .left_out
            .iter()
            .map(|left| (left.id.clone(), why(&left.reason)))
            .collect();
        self.unknown_values = batch
            .unknown_values
            .iter()
            .map(|v| format!("{} {} {:?}", v.id, v.field, v.text))
            .collect();
    }

    pub(crate) fn listed(&mut self, types: &[String]) {
        self.open += 1;
        self.listed += 1;
        for kind in types {
            *self.by_type.entry(kind.clone()).or_default() += 1;
        }
    }

    /// The counts on one line. No state text.
    pub fn summary(&self) -> String {
        let types: Vec<String> = self
            .by_type
            .iter()
            .map(|(kind, n)| format!("{kind} {n}"))
            .collect();
        format!(
            "{} filings, {} returned, {} left out, {} open, {} listed ({}), {} closed ids, {} in review",
            self.counted,
            self.returned,
            self.left_out.len(),
            self.open,
            self.listed,
            types.join(", "),
            self.closed_ids,
            self.review.len(),
        )
    }

    pub fn markdown(&self, refusal: Option<&str>) -> String {
        let mut text = String::from("## Daily refresh\n\n");
        match refusal {
            Some(why) => {
                text.push_str("**Refused. Nothing was published; the last good site stays up.**\n");
                block(&mut text, [why.to_string()]);
            }
            None => text.push_str("The checks passed.\n"),
        }
        let before = self
            .listed_before
            .map_or("none".to_string(), |n| n.to_string());
        // Writing to a `String` cannot fail.
        let _ = write!(
            text,
            "\n{}\n\nListed in the live file before this run: {before}\n",
            self.summary()
        );
        let pairs = |list: &[(String, String)]| -> Vec<String> {
            list.iter().map(|(id, why)| format!("{id} {why}")).collect()
        };
        for (title, lines) in [
            ("Left out", pairs(&self.left_out)),
            ("Unknown values", self.unknown_values.clone()),
            ("Open filings for a person to review", pairs(&self.review)),
        ] {
            let _ = write!(text, "\n### {title} ({})\n", lines.len());
            block(&mut text, lines);
        }
        text
    }
}

fn why(reason: &LeftOutReason) -> String {
    match reason {
        LeftOutReason::Missing { field } => format!("no {field}"),
        LeftOutReason::Invalid { field, text } => format!("bad {field} {text:?}"),
    }
}

/// One line of state text, safe to print: no line breaks or control characters.
pub fn one_line(text: &str) -> String {
    let mut line: String = text
        .chars()
        .take(TEXT_LIMIT + 1)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if text.chars().count() > TEXT_LIMIT {
        line.pop();
        line.push('…');
    }
    line
}

/// An indented code block. Nothing on a single indented line can end it.
fn block(text: &mut String, lines: impl IntoIterator<Item = String>) {
    let mut lines = lines.into_iter().peekable();
    if lines.peek().is_none() {
        return;
    }
    text.push('\n');
    for line in lines.by_ref().take(LIST_LIMIT) {
        let _ = writeln!(text, "    {}", one_line(&line));
    }
    let more = lines.count();
    if more > 0 {
        let _ = writeln!(text, "    and {more} more");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_text_cannot_leave_its_block() {
        let report = Report {
            unknown_values: vec!["1 status \"a\n\n```\n<img src=x>\r\n# heading\"".into()],
            ..Report::default()
        };
        let text = report.markdown(Some("bad\n::error::reply"));
        for marker in ["<img", "```", "# heading", "::error::"] {
            let line = text.lines().find(|l| l.contains(marker)).unwrap();
            assert!(line.starts_with("    "), "{line:?}");
        }
    }

    #[test]
    fn long_text_and_long_lists_are_cut() {
        assert_eq!(one_line(&"é".repeat(500)).chars().count(), TEXT_LIMIT + 1);
        let report = Report {
            review: vec![("1".into(), "why".into()); LIST_LIMIT + 3],
            ..Report::default()
        };
        assert!(report.markdown(None).contains("    and 3 more\n"));
    }
}
