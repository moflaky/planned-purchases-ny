//! Splits a description into words, so that rules match whole words and never
//! letters inside a longer word.

/// What separated a word from the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Break {
    None,
    /// A comma: a phrase does not reach across it.
    Comma,
    /// A semicolon or the end of a sentence.
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Word {
    /// As written, for rules that care about capitals.
    pub text: String,
    pub lower: String,
    pub before: Break,
}

/// Letters and digits make words; everything else only separates them.
/// `glued` lists words that may follow two capitals with no space.
pub(crate) fn words(text: &str, glued: &[String]) -> Vec<Word> {
    let mut words = Vec::new();
    let mut run = String::new();
    let mut before = Break::None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphanumeric() {
            run.push(c);
            continue;
        }
        push_run(&mut words, &mut run, &mut before, glued);
        let ends_sentence = c == '.' && chars.peek().is_none_or(|next| next.is_whitespace());
        if c == ';' || ends_sentence {
            before = Break::Stop;
        } else if c == ',' && before == Break::None {
            before = Break::Comma;
        }
    }
    push_run(&mut words, &mut run, &mut before, glued);
    words
}

fn push_run(words: &mut Vec<Word>, run: &mut String, before: &mut Break, glued: &[String]) {
    for text in unglue(run, glued) {
        words.push(Word {
            lower: text.to_lowercase(),
            text,
            before: std::mem::replace(before, Break::None),
        });
    }
    run.clear();
}

/// The state glues words together. A capital after a small letter starts a new
/// word (`andRadiology`), and so does small text after a run of capitals
/// (`MRIsuite`). After only two capitals it may as well be a slip of the shift
/// key (`ORthopedic`), so there the rest must be a word in `glued`.
fn unglue(run: &str, glued: &[String]) -> Vec<String> {
    let chars: Vec<char> = run.chars().collect();
    let mut parts = Vec::new();
    let mut start = 0;
    for i in 1..chars.len() {
        let after_small = chars[i - 1].is_lowercase() && chars[i].is_uppercase();
        let after_capitals = i - start >= 2
            && chars[start..i].iter().all(|c| c.is_uppercase())
            && chars[i..].len() >= 3
            && chars[i..].iter().all(|c| c.is_lowercase())
            && (i - start > 2 || is_listed(&chars[i..], glued));
        if after_small || after_capitals {
            parts.push(chars[start..i].iter().collect());
            start = i;
        }
    }
    if start < chars.len() {
        parts.push(chars[start..].iter().collect());
    }
    parts
}

/// Whether `rest` is one of the listed words or its plural.
fn is_listed(rest: &[char], glued: &[String]) -> bool {
    let rest: String = rest.iter().collect();
    glued
        .iter()
        .any(|word| rest == *word || rest.strip_suffix('s') == Some(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(input: &str) -> Vec<String> {
        let glued = ["box".to_string()];
        words(input, &glued).into_iter().map(|w| w.text).collect()
    }

    #[test]
    fn punctuation_separates_words() {
        assert_eq!(
            texts("Bi-Plane PET/CT (two) 1.5T"),
            ["Bi", "Plane", "PET", "CT", "two", "1", "5T"]
        );
    }

    #[test]
    fn glued_words_are_parted() {
        assert_eq!(
            texts("a MRIsuite andRadiology"),
            ["a", "MRI", "suite", "and", "Radiology"]
        );
        assert_eq!(texts("ORs ICUs MRIs"), ["ORs", "ICUs", "MRIs"]);
        assert_eq!(texts("ABboxes ABbox"), ["ABboxes", "AB", "box"]);
        assert_eq!(texts("ORthopedic"), ["ORthopedic"]);
    }

    #[test]
    fn breaks_are_remembered() {
        let breaks: Vec<Break> = words("One, two. Three; St.John four", &[])
            .into_iter()
            .map(|w| w.before)
            .collect();
        use Break::{Comma, None, Stop};
        assert_eq!(breaks, [None, Comma, Stop, Stop, None, None]);
    }
}
