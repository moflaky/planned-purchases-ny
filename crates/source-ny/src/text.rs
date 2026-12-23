//! Repairs for the state's free text. Each rule answers damage seen in real
//! filings; when in doubt the text is left as it was written.

/// Words the state has been seen to run together with no capital to show where.
const RUN_TOGETHER: [(&str, &str); 3] = [
    ("performrenovations", "perform renovations"),
    ("forfuture", "for future"),
    ("memberunder", "member under"),
];

/// Short words seen glued to the next one, as in `andRadiology`.
const GLUED_BEFORE: [&str; 4] = ["and", "the", "new", "by"];

/// Words seen glued to the one before, as in `EmergencyDepartment`. A general
/// "split before a capital" rule would break names such as `HealthAlliance`.
const GLUED_AFTER: [&str; 3] = ["Department", "Therapy", "Pathology"];

/// Repairs spacing and damaged punctuation. Safe for names as well as prose.
pub(crate) fn tidy(raw: &str) -> String {
    let seen: String = raw
        .chars()
        .filter(|c| !is_invisible(*c))
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let collapsed = seen.split_whitespace().collect::<Vec<_>>().join(" ");
    fix_spacing(&repair_question_marks(&collapsed))
}

/// Characters that show nothing but can reverse the text around them, or make a
/// name that looks empty pass for text.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{AD}'
            | '\u{61C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
    )
}

/// [`tidy`], plus splitting the glued words that descriptions have.
pub(crate) fn clean_description(raw: &str) -> String {
    tidy(raw)
        .split(' ')
        .map(unglue)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The state's export turns apostrophes and dashes into `?`.
fn repair_question_marks(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if c != '?' {
            out.push(c);
            continue;
        }
        let before = i.checked_sub(1).map(|j| chars[j]);
        let after = chars.get(i + 1).copied();
        let possessive = before.is_some_and(char::is_alphabetic)
            && after == Some('s')
            && !chars.get(i + 2).is_some_and(|c| c.is_alphanumeric());
        if possessive {
            out.push('\'');
        } else if before.is_none_or(|c| c == ' ') {
            // A real question mark follows its word directly, so one after a
            // space is a lost dash. At either end there is nothing to join.
            if before.is_some() && after.is_some() {
                out.push('-');
                if after != Some(' ') {
                    out.push(' ');
                }
            }
        } else {
            out.push('?');
        }
    }
    out.trim().to_string()
}

/// Adds the space missing after a comma and removes one wrongly put before it.
fn fix_spacing(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        if matches!(c, ',' | ';' | '.') && next.is_none_or(|n| n == ' ') {
            // Not before `.25`, where the space belongs to the number.
            out.truncate(out.trim_end().len());
        }
        out.push(c);
        if matches!(c, ',' | ';' | ':') && next.is_some_and(char::is_alphabetic) {
            out.push(' ');
        }
    }
    out
}

fn unglue(word: &str) -> String {
    let mut word = word.to_string();
    for (joined, parted) in RUN_TOGETHER {
        word = word.replace(joined, parted);
    }
    for short in GLUED_BEFORE {
        let starts_a_word = word.strip_prefix(short).is_some_and(|rest| {
            let mut rest = rest.chars();
            rest.next().is_some_and(char::is_uppercase)
                && rest.next().is_some_and(char::is_lowercase)
        });
        if starts_a_word {
            word.insert(short.len(), ' ');
            break;
        }
    }
    for long in GLUED_AFTER {
        if let Some(at) = word.find(long)
            && word[..at].ends_with(char::is_lowercase)
        {
            word.insert(at, ' ');
        }
    }
    word
}

/// Title case for a town name, or `None` if the text is not one.
pub(crate) fn tidy_city(raw: &str) -> Option<String> {
    let mut text = tidy(raw);
    // Some older filings append the state: "Elmira, New York".
    if let Some((town, state)) = text.rsplit_once(',')
        && ["new york", "ny"].contains(&state.trim().to_lowercase().as_str())
    {
        text = town.to_string();
    }
    if text.is_empty() || text.eq_ignore_ascii_case("NY") {
        return None;
    }
    // Each piece ends with its separator, so joining them restores the text.
    let words = text.split_inclusive([' ', '-', '/']);
    Some(words.enumerate().map(title_word).collect())
}

fn title_word((index, word): (usize, &str)) -> String {
    let lower = word.to_lowercase();
    // As in "Hastings-on-Hudson" and "Town of Greece".
    if index > 0 && ["on-", "on ", "of "].contains(&lower.as_str()) {
        return lower;
    }
    // Mixed case is kept, so "LeRoy" and "McLean" survive.
    let one_case = !word.chars().any(char::is_uppercase) || !word.chars().any(char::is_lowercase);
    let mut chars: Vec<char> = if one_case { &lower } else { word }.chars().collect();
    let after_mc = (one_case && lower.starts_with("mc")).then_some(2);
    for at in [Some(0), after_mc].into_iter().flatten() {
        if let Some(c) = chars.get_mut(at) {
            *c = c.to_ascii_uppercase();
        }
    }
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(cases: &[(&str, &str)]) {
        for (raw, expected) in cases {
            assert_eq!(clean_description(raw), *expected, "{raw}");
        }
    }

    #[test]
    fn stray_question_marks_become_apostrophes_and_dashes() {
        check(&[
            (
                "upgrades the Hospital?s Labor unit",
                "upgrades the Hospital's Labor unit",
            ),
            ("Brooklyn ? Safety Net", "Brooklyn - Safety Net"),
            ("Therapy ?Speech Pathology", "Therapy - Speech Pathology"),
            ("with no construction ?", "with no construction"),
        ]);
    }

    #[test]
    fn missing_spaces_are_restored() {
        check(&[
            (
                "Accelerator andRadiology and performrenovations",
                "Accelerator and Radiology and perform renovations",
            ),
            (
                "a new EmergencyDepartment (ED), a newPhlebotomy suite",
                "a new Emergency Department (ED), a new Phlebotomy suite",
            ),
            (
                "Speech LanguagePathology at 640 Hawkins Avenue,Ronkonkoma",
                "Speech Language Pathology at 640 Hawkins Avenue, Ronkonkoma",
            ),
            ("Main  Street , Troy", "Main Street, Troy"),
        ]);
    }

    #[test]
    fn characters_nobody_can_see_are_dropped() {
        check(&[
            ("Replace \u{202E}IRM\u{202C} unit", "Replace IRM unit"),
            ("CT\u{0} scan\u{7}ner\u{85}", "CT scan ner"),
            ("\u{FEFF}\u{200B}", ""),
        ]);
        // Letters written right to left are ordinary text.
        check(&[("Clinic \u{5E9}\u{5DC}", "Clinic \u{5E9}\u{5DC}")]);
    }

    #[test]
    fn what_is_already_right_survives() {
        for text in [
            "Is this a real question?",
            "Transfer .25% and 90.1% interest in St. John's, N.Y.",
            "Add 1,000 sq. ft. and a 1.5T unit",
            "HealthAlliance, McKinley, DaVinci and BioMatrix d/b/a ArchCare",
            "Construct a cancer care center - SNTP - SW1",
        ] {
            assert_eq!(clean_description(text), text);
        }
    }

    #[test]
    fn cities_are_title_cased() {
        for (raw, expected) in [
            ("BRONX", "Bronx"),
            ("Huntington station", "Huntington Station"),
            ("Hastings-On-Hudson", "Hastings-on-Hudson"),
            ("Town of Greece", "Town of Greece"),
            ("MCGRAW", "McGraw"),
            ("LeRoy", "LeRoy"),
            ("WARD'S ISLAND", "Ward's Island"),
            ("Ballston  Lake", "Ballston Lake"),
            ("St. James", "St. James"),
            ("ELMIRA, NEW YORK", "Elmira"),
            ("New York", "New York"),
        ] {
            assert_eq!(tidy_city(raw).as_deref(), Some(expected), "{raw}");
        }
    }

    #[test]
    fn a_bare_state_is_not_a_city() {
        assert_eq!(tidy_city("NY"), None);
        assert_eq!(tidy_city("   "), None);
    }
}
