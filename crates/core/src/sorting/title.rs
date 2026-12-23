//! The short title of a listed filing.

use super::config::Kind;
use super::phrase::Searched;

/// Longest title cut from a description, in characters.
const LONGEST: usize = 70;

/// Words a cut title should not end on.
const DANGLING: [&str; 12] = [
    "a", "an", "and", "at", "for", "in", "of", "on", "or", "the", "to", "with",
];

/// The type's template if the filing has one type and says what the template
/// claims; otherwise the start of the state's own words, which claims nothing
/// new. A filing with several types is not summed up by one of them.
pub(super) fn title(listed: &[&Kind], text: &Searched, description: &str) -> String {
    let template = match listed {
        [kind] => kind
            .titles
            .iter()
            .find(|(_, when)| when.iter().any(|phrase| phrase.find(text).next().is_some())),
        _ => None,
    };
    match template {
        Some((title, _)) => title.clone(),
        None => opening(description),
    }
}

/// The start of a description, cut at a word.
fn opening(description: &str) -> String {
    let description = description.trim();
    let Some((limit, _)) = description.char_indices().nth(LONGEST) else {
        return description.to_string();
    };
    // Include the character at the limit: a space there means the last word fits.
    let head = &description[..limit
        + description[limit..]
            .chars()
            .next()
            .map_or(0, char::len_utf8)];
    let mut cut = head
        .rfind(' ')
        .map_or(&description[..limit], |at| &head[..at]);
    loop {
        cut = cut.trim_end_matches(|c: char| !c.is_alphanumeric() && c != ')');
        match cut.rsplit_once(' ') {
            Some((rest, last)) if DANGLING.contains(&last.to_lowercase().as_str()) => cut = rest,
            _ => break,
        }
    }
    if cut.is_empty() {
        cut = &description[..limit];
    }
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_description_is_the_title() {
        assert_eq!(opening(" Do the thing "), "Do the thing");
    }

    #[test]
    fn a_long_one_is_cut_at_a_word_and_never_ends_on_a_joining_word() {
        let long = "Perform renovations to the third floor of the main building to relocate, \
                    and to expand the rest";
        let title = opening(long);
        assert_eq!(
            title,
            "Perform renovations to the third floor of the main building…"
        );
        assert!(title.chars().count() <= LONGEST + 1);
    }

    #[test]
    fn one_very_long_word_is_cut_anyway() {
        let title = opening(&"x".repeat(200));
        assert_eq!(title.chars().count(), LONGEST + 1);
    }
}
