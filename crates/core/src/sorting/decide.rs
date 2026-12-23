//! Decides one filing. The order of the checks is the policy: see
//! `docs/learn/sorting.md`.

use std::fmt;
use std::ops::Range;

use super::config::{Kind, RuleSet, WithoutAction};
use super::phrase::{Phrase, Searched};
use super::title::title;
use super::words::{Break, Word, words};
use crate::Filing;

/// What to do with one filing, and which rule decided it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Listed {
        /// Type ids, in the order of the filter list. Never empty.
        types: Vec<String>,
        /// Never blank.
        title: String,
        /// The term and the action that put each type there.
        rules: Vec<Rule>,
    },
    NotRelevant {
        reason: Exclusion,
        rule: Rule,
    },
    /// A person should look. Not published.
    Review {
        reason: Doubt,
        rule: Rule,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exclusion {
    OwnershipChange,
    /// Everything it names is being taken out, or left unchanged.
    RemovalsOnly,
    /// A type is named but nothing real happens to it.
    NoRealChange,
    /// Only kinds of equipment the site does not cover.
    OtherKind,
    /// A type is named only in passing, or for the space around it.
    PassingMention,
    NothingNamed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doubt {
    BlankDescription,
    /// A type is named but no action is.
    NoAction,
    /// Wording that suggests a type without naming it.
    UncertainType,
    /// A large building project that names no type.
    BigProject,
    UnnamedEquipment,
}

/// What a decision rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    /// A phrase in a list of a config file.
    Phrase {
        file: String,
        list: &'static str,
        phrase: String,
    },
    /// What the filing was submitted to the state as.
    Application(&'static str),
    /// No phrase applied.
    None,
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Phrase { file, list, phrase } => write!(f, "{file} {list} {phrase:?}"),
            Self::Application(flag) => write!(f, "application type: {flag}"),
            Self::None => write!(f, "no rule matched"),
        }
    }
}

impl fmt::Display for Exclusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OwnershipChange => "change of operator or owner",
            Self::RemovalsOnly => "only removals or things left unchanged",
            Self::NoRealChange => "no addition or work on what it names",
            Self::OtherKind => "equipment the site does not cover",
            Self::PassingMention => "a passing mention or support space only",
            Self::NothingNamed => "names no equipment, rooms or beds",
        })
    }
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BlankDescription => "blank description",
            Self::NoAction => "a type is named with no action",
            Self::UncertainType => "may be one of the types",
            Self::BigProject => "large project that names no type",
            Self::UnnamedEquipment => "equipment of an unstated kind",
        })
    }
}

/// How one type fared on a filing.
enum Found {
    Listed(Vec<Rule>),
    /// Named, but nothing is being done to it.
    Idle(Rule),
    /// Named only in passing, or only in words that were set aside.
    Passing(Rule),
    SetAside(Rule),
    Absent,
}

impl RuleSet {
    pub fn sort(&self, filing: &Filing) -> Decision {
        let shared = &self.shared;
        let words = words(&filing.description);
        let mut set_aside = vec![false; words.len()];

        // A new operator is not a purchase, whatever else the filing says.
        let everything = self.searched(&words, &set_aside);
        if let Some(rule) = first(
            &everything,
            &shared.file,
            "ownership_change",
            &shared.ownership_change,
        ) {
            return not_relevant(Exclusion::OwnershipChange, rule);
        }
        if filing.application.ownership_change {
            let rule = Rule::Application("ownership change");
            return not_relevant(Exclusion::OwnershipChange, rule);
        }
        if words.is_empty() {
            return review(Doubt::BlankDescription, Rule::None);
        }

        // What is removed or left unchanged is read by no rule after this.
        let removed = self.spans(&words, &shared.removals, Break::Stop);
        let unchanged = self.spans(&words, &shared.no_change, Break::Comma);
        for span in removed.into_iter().chain(unchanged) {
            set_aside[span].fill(true);
        }
        let nothing_aside = vec![false; words.len()];
        let whole = self.searched(&words, &nothing_aside);
        let kept = self.searched(&words, &set_aside);

        let mut types = Vec::new();
        let mut rules = Vec::new();
        let mut listed_kinds = Vec::new();
        let (mut idle, mut skipped, mut passing, mut aside) = (None, None, None, None);
        for kind in &self.types {
            match self.look_for(kind, &kept, &whole) {
                Found::Listed(found) => {
                    types.push(kind.id.clone());
                    listed_kinds.push(kind);
                    rules.extend(found);
                }
                Found::Idle(rule) => match kind.without_action {
                    WithoutAction::Review => idle = idle.or(Some(rule)),
                    WithoutAction::NotRelevant => skipped = skipped.or(Some(rule)),
                },
                Found::Passing(rule) => passing = passing.or(Some(rule)),
                Found::SetAside(rule) => aside = aside.or(Some(rule)),
                Found::Absent => {}
            }
        }
        if !types.is_empty() {
            let title = title(&listed_kinds, &kept, &filing.description);
            return Decision::Listed {
                types,
                title,
                rules,
            };
        }

        // Nothing to list. Doubts go to a person before anything is dropped.
        if let Some(rule) = idle {
            return review(Doubt::NoAction, rule);
        }
        let hint = self
            .types
            .iter()
            .find_map(|kind| first(&kept, &kind.file, "hints", &kind.hints));
        if let Some(rule) = hint {
            return review(Doubt::UncertainType, rule);
        }
        let shared_rule = |list, phrases| first(&kept, &shared.file, list, phrases);
        if let Some(rule) = shared_rule("big_projects", &shared.big_projects) {
            return review(Doubt::BigProject, rule);
        }
        if let Some(rule) = skipped {
            return not_relevant(Exclusion::NoRealChange, rule);
        }
        if let Some(rule) = shared_rule("other_kinds", &shared.other_kinds) {
            return not_relevant(Exclusion::OtherKind, rule);
        }
        if let Some(rule) = shared_rule("equipment_words", &shared.equipment_words) {
            return review(Doubt::UnnamedEquipment, rule);
        }
        if let Some(rule) = passing {
            return not_relevant(Exclusion::PassingMention, rule);
        }
        if let Some(rule) = aside {
            return not_relevant(Exclusion::RemovalsOnly, rule);
        }
        if filing.application.filed_as_equipment {
            let rule = Rule::Application("filed as equipment");
            return review(Doubt::UnnamedEquipment, rule);
        }
        not_relevant(Exclusion::NothingNamed, Rule::None)
    }

    fn searched<'a>(&'a self, words: &'a [Word], set_aside: &'a [bool]) -> Searched<'a> {
        Searched {
            words,
            set_aside,
            small_words: &self.shared.small_words,
        }
    }

    /// The stretches that start with one of `openers` and run until an action
    /// begins or punctuation of at least `end` is met.
    fn spans(&self, words: &[Word], openers: &[Phrase], end: Break) -> Vec<Range<usize>> {
        let nothing_aside = vec![false; words.len()];
        let text = self.searched(words, &nothing_aside);
        let ends_here = |at: usize| {
            let punctuation = match words[at].before {
                Break::Stop => true,
                Break::Comma => end == Break::Comma,
                Break::None => false,
            };
            punctuation
                || self
                    .shared
                    .actions
                    .iter()
                    .any(|a| a.match_at(&text, at).is_some())
        };
        openers
            .iter()
            .flat_map(|opener| opener.find(&text))
            .map(|opened| {
                let until = (opened.end..words.len()).find(|&at| ends_here(at));
                opened.start..until.unwrap_or(words.len())
            })
            .collect()
    }

    fn look_for(&self, kind: &Kind, kept: &Searched, whole: &Searched) -> Found {
        let shared = &self.shared;
        let rule = |list, phrase: &Phrase| Rule::Phrase {
            file: kind.file.clone(),
            list,
            phrase: phrase.written.clone(),
        };
        let ranges = |phrases: &[Phrase]| -> Vec<Range<usize>> {
            phrases.iter().flat_map(|p| p.find(kept)).collect()
        };
        let passing = ranges(&kind.passing);
        let keep = ranges(&kind.keep);
        let lead_ins = ranges(&shared.passing_before);
        let overlaps = |a: &Range<usize>, b: &Range<usize>| a.start < b.end && b.start < a.end;
        let counts = |mention: &Range<usize>| {
            if keep.iter().any(|k| overlaps(k, mention)) {
                return true;
            }
            // A prep or recovery area is the space around the thing, not the thing.
            let supported = kept
                .words
                .get(mention.end)
                .is_some_and(|next| next.before == Break::None)
                && shared
                    .support_space
                    .iter()
                    .any(|p| p.match_at(kept, mention.end).is_some());
            // "next to the existing ..." with only small words in between.
            let led_in = lead_ins.iter().any(|lead| {
                lead.end <= mention.start
                    && (lead.end..mention.start)
                        .all(|i| shared.small_words.contains(&kept.words[i].lower))
            });
            !supported && !led_in && !passing.iter().any(|p| overlaps(p, mention))
        };

        let mut named = None;
        let mut in_passing = None;
        for term in &kind.terms {
            for mention in term.find(kept) {
                if counts(&mention) {
                    named = named.or(Some(term));
                } else {
                    in_passing = in_passing.or(Some(term));
                }
            }
        }
        let Some(term) = named else {
            if let Some(term) = in_passing {
                return Found::Passing(rule("terms", term));
            }
            let dropped = kind.terms.iter().find(|t| t.find(whole).next().is_some());
            return dropped.map_or(Found::Absent, |t| Found::SetAside(rule("terms", t)));
        };

        let on_paper = kind
            .paper_moves
            .iter()
            .any(|p| p.find(kept).next().is_some());
        let own =
            (!kind.actions.is_empty()).then(|| first(kept, &kind.file, "actions", &kind.actions));
        let action = own.unwrap_or_else(|| {
            first(kept, &shared.file, "actions", &shared.actions)
                .or_else(|| first(kept, &shared.file, "also_counts", &shared.also_counts))
        });
        let action = action.or_else(|| {
            (!on_paper)
                .then(|| first(kept, &kind.file, "adding", &kind.adding))
                .flatten()
        });
        match action {
            Some(action) => Found::Listed(vec![rule("terms", term), action]),
            None => Found::Idle(rule("terms", term)),
        }
    }
}

/// The first phrase of a list that matches, as the rule to report.
fn first(text: &Searched, file: &str, list: &'static str, phrases: &[Phrase]) -> Option<Rule> {
    let phrase = phrases.iter().find(|p| p.find(text).next().is_some())?;
    Some(Rule::Phrase {
        file: file.to_string(),
        list,
        phrase: phrase.written.clone(),
    })
}

fn not_relevant(reason: Exclusion, rule: Rule) -> Decision {
    Decision::NotRelevant { reason, rule }
}

fn review(reason: Doubt, rule: Rule) -> Decision {
    Decision::Review { reason, rule }
}
