//! The short title of a listed filing.

use super::config::{Kind, Shared, Title};
use super::phrase::{Phrase, Searched};
use super::words::{Break, words};

/// Longest title cut from a description, in characters.
const LONGEST: usize = 70;

/// Words a cut title should not end on.
const DANGLING: [&str; 12] = [
    "a", "an", "and", "at", "for", "in", "of", "on", "or", "the", "to", "with",
];

/// The type's template if the filing has one type and says what the template
/// claims; otherwise the start of the state's own words, which claims nothing
/// new. A filing with several types is not summed up by one of them.
///
/// `kept` is what the filing plans; `whole` is everything it says.
pub(super) fn title(
    listed: &[&Kind],
    shared: &Shared,
    kept: &Searched,
    whole: &Searched,
    description: &str,
) -> String {
    let fits = |title: &&Title| {
        title.when.iter().any(|phrase| says(shared, kept, phrase))
            && !title.unless.iter().any(|p| p.find(whole).next().is_some())
    };
    let template = match listed {
        [kind] => kind.titles.iter().find(fits),
        _ => None,
    };
    match template {
        Some(found) => found.title.clone(),
        None => opening(&without_boilerplate(shared, description)),
    }
}

/// A match counts only where the thing it names ends. "new light" must not be
/// read out of "new light switches". Wording that ends in an action, such as
/// "to replace", names no thing there.
fn says(shared: &Shared, text: &Searched, phrase: &Phrase) -> bool {
    phrase.find(text).any(|found| {
        let ends_in_action = shared
            .actions
            .iter()
            .any(|action| action.match_at(text, found.end - 1).is_some());
        let at_an_end = text.words.get(found.end).is_none_or(|next| {
            next.before != Break::None || shared.name_ends.contains(&next.lower)
        });
        ends_in_action || at_an_end
    })
}

/// Drops an opening such as "Perform work to" when an action follows it, so the
/// title starts with what is planned.
fn without_boilerplate(shared: &Shared, description: &str) -> String {
    let description = description.trim();
    for boilerplate in &shared.title_openings {
        let length = boilerplate.len();
        let starts = description
            .get(..length)
            .is_some_and(|head| head.eq_ignore_ascii_case(boilerplate));
        if !starts || !description[length..].starts_with(' ') {
            continue;
        }
        let rest = description[length..].trim_start();
        let rest_words = words(rest, &shared.glued_words);
        let text = Searched {
            words: &rest_words,
            set_aside: &vec![false; rest_words.len()],
            small_words: &shared.small_words,
        };
        let an_action = |p: &Phrase| !rest_words.is_empty() && p.match_at(&text, 0).is_some();
        if shared.actions.iter().any(an_action) {
            let mut letters = rest.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            return first.chain(letters).collect();
        }
    }
    description.to_string()
}

/// The start of a description, cut at a word.
fn opening(description: &str) -> String {
    let description = description.trim();
    let Some((limit, _)) = description.char_indices().nth(LONGEST) else {
        return description.trim_end_matches(['.', ' ']).to_string();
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
