//! The phrases written in the config files, and how they match words.
//! `config/equipment/README.md` explains the notation to whoever edits it.

use std::ops::Range;

use super::words::{Break, Word, words};

/// The most words `...` stands for.
const ANY_WORDS_LIMIT: usize = 8;

#[derive(Debug)]
pub(crate) struct Phrase {
    /// As written in the file, for tracing a decision back to it.
    pub written: String,
    parts: Vec<Part>,
}

#[derive(Debug)]
enum Part {
    Word(Pattern),
    /// `..`: any number of the "small words" and numbers.
    SmallWords,
    /// `...`: a few words of any kind.
    AnyWords,
}

#[derive(Debug)]
struct Pattern {
    text: String,
    /// Written in capitals, so it matches only capitals.
    exact_case: bool,
    /// Ends in `*`: matches any word that starts this way.
    prefix: bool,
}

/// The text being searched: its words, and which of them a rule has set aside.
pub(crate) struct Searched<'a> {
    pub words: &'a [Word],
    pub set_aside: &'a [bool],
    pub small_words: &'a [String],
}

impl Phrase {
    /// `Err` says what is wrong with the phrase.
    pub fn parse(written: &str) -> Result<Self, String> {
        let allowed = |c: char| c.is_alphanumeric() || " -/&'*.".contains(c);
        if let Some(bad) = written.chars().find(|&c| !allowed(c)) {
            return Err(format!("{written:?}: the character {bad:?} means nothing"));
        }
        let mut parts = Vec::new();
        for token in written.split_whitespace() {
            match token {
                ".." => parts.push(Part::SmallWords),
                "..." => parts.push(Part::AnyWords),
                _ => parse_token(token, &mut parts)
                    .map_err(|problem| format!("{written:?}: {problem}"))?,
            }
        }
        let is_word = |part: Option<&Part>| matches!(part, Some(Part::Word(_)));
        if !is_word(parts.first()) || !is_word(parts.last()) {
            return Err(format!("{written:?}: must begin and end with a word"));
        }
        Ok(Self {
            written: written.to_string(),
            parts,
        })
    }

    /// Where a match starting at word `start` ends, if there is one.
    pub fn match_at(&self, text: &Searched, start: usize) -> Option<usize> {
        match_parts(&self.parts, text, start, start)
    }

    /// Every match, as ranges of word positions.
    pub fn find<'a>(&'a self, text: &'a Searched) -> impl Iterator<Item = Range<usize>> + 'a {
        (0..text.words.len()).filter_map(move |start| Some(start..self.match_at(text, start)?))
    }
}

/// One written word, which may be several: `well-known` is `well` then `known`.
fn parse_token(token: &str, parts: &mut Vec<Part>) -> Result<(), String> {
    let (body, prefix) = match token.strip_suffix('*') {
        Some(body) => (body, true),
        None => (token, false),
    };
    if body.contains(['*', '.']) {
        return Err("`*` goes at the end of a word, and dots only as `..` or `...`".into());
    }
    let pieces = words(body);
    if pieces.is_empty() {
        return Err("there is no word in it".into());
    }
    let last = pieces.len() - 1;
    for (i, word) in pieces.into_iter().enumerate() {
        let capitals = word.text.chars().filter(|c| c.is_uppercase()).count();
        let exact_case = capitals >= 2 && !word.text.chars().any(char::is_lowercase);
        parts.push(Part::Word(Pattern {
            text: if exact_case { word.text } else { word.lower },
            exact_case,
            prefix: prefix && i == last,
        }));
    }
    Ok(())
}

impl Pattern {
    /// `last` lets the final word of a phrase also match its plural in `s`.
    fn matches(&self, word: &Word, last: bool) -> bool {
        let found = if self.exact_case {
            &word.text
        } else {
            &word.lower
        };
        if self.prefix {
            return found.starts_with(&self.text);
        }
        found == &self.text || (last && found.strip_suffix('s') == Some(&self.text))
    }
}

/// Tries to match `parts` from word `at`; `start` is where the phrase began.
fn match_parts(parts: &[Part], text: &Searched, start: usize, at: usize) -> Option<usize> {
    let Some((part, rest)) = parts.split_first() else {
        return Some(at);
    };
    // A phrase stays within one comma-free stretch, and never uses a word that
    // was set aside.
    let usable = at < text.words.len()
        && !text.set_aside[at]
        && (at == start || text.words[at].before == Break::None);
    match part {
        Part::Word(pattern) => {
            if usable && pattern.matches(&text.words[at], rest.is_empty()) {
                match_parts(rest, text, start, at + 1)
            } else {
                None
            }
        }
        Part::SmallWords => match_parts(rest, text, start, at).or_else(|| {
            let word = text.words.get(at)?;
            let small = word.lower.chars().all(|c| c.is_ascii_digit())
                || text.small_words.contains(&word.lower);
            (usable && small).then(|| match_parts(parts, text, start, at + 1))?
        }),
        Part::AnyWords => {
            let mut next = at;
            loop {
                if let Some(end) = match_parts(rest, text, start, next) {
                    return Some(end);
                }
                let free = next < text.words.len()
                    && !text.set_aside[next]
                    && text.words[next].before == Break::None;
                if !free || next - at >= ANY_WORDS_LIMIT {
                    return None;
                }
                next += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(phrase: &str, text: &str) -> bool {
        let phrase = Phrase::parse(phrase).unwrap();
        let words = words(text);
        let small = ["a", "an", "new", "existing"].map(String::from);
        let searched = Searched {
            words: &words,
            set_aside: &vec![false; words.len()],
            small_words: &small,
        };
        phrase.find(&searched).next().is_some()
    }

    #[test]
    fn whole_words_only() {
        assert!(matches("ab", "one ab two"));
        assert!(!matches("ab", "one cab, abc and crab"));
    }

    #[test]
    fn capitals_must_be_capitals() {
        assert!(matches("AB", "an AB and two ABs"));
        assert!(!matches("AB", "Ab, ab"));
        assert!(matches("Widget", "one widget"));
    }

    #[test]
    fn plurals_and_word_starts() {
        assert!(matches("red box", "two red boxs"));
        assert!(!matches("red boxes", "one red box"));
        assert!(matches("renovat*", "renovations"));
    }

    #[test]
    fn gaps() {
        assert!(matches("replace .. box", "replace an existing 2 box"));
        assert!(!matches("replace .. box", "replace flooring near box"));
        assert!(matches("replace ... box", "replace flooring near box"));
        assert!(!matches("replace ... box", "replace flooring, near box"));
    }

    #[test]
    fn a_phrase_does_not_reach_across_a_comma() {
        assert!(!matches("red box", "painted red, box kept"));
        assert!(matches("red box", "red-box"));
    }

    #[test]
    fn mistakes_are_refused() {
        for bad in [
            "",
            "..",
            ".. box",
            "box ...",
            "a|b",
            "bo*x",
            "box (old)",
            "a . b",
        ] {
            assert!(Phrase::parse(bad).is_err(), "{bad:?}");
        }
    }
}
