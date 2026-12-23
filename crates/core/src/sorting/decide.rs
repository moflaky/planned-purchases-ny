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
    /// Something of a type is removed, and something unnamed takes its place.
    MayReplace,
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
            Self::MayReplace => "may replace what it removes",
            Self::UnnamedEquipment => "equipment of an unstated kind",
        })
    }
}

/// How one type fared on a filing.
enum Found {
    Listed(Vec<Rule>),
    /// Named, but nothing is being done to it.
    Idle(Rule),
    /// Named only by a word that may not mean it.
    Unsure(Rule),
    /// Named only in passing, or only in words that were set aside.
    Passing(Rule),
    SetAside(Rule),
    Absent,
}

/// What a filing takes out or leaves alone, and what follows from that.
struct Changes {
    /// Words that name nothing planned.
    set_aside: Vec<bool>,
    /// The same, except that what is removed and then put back is readable.
    readable: Vec<bool>,
    /// The filing says that nothing is being built.
    no_building: bool,
    /// Set when a removed type may be replaced by something unnamed.
    replaced: Option<Rule>,
}

impl RuleSet {
    pub fn sort(&self, filing: &Filing) -> Decision {
        let shared = &self.shared;
        let words = words(&filing.description, &shared.glued_words);
        let nothing_aside = vec![false; words.len()];
        let whole = self.searched(&words, &nothing_aside);

        // A new operator is not a purchase, whatever else the filing says.
        if let Some(rule) = first(
            &whole,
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

        let changes = self.changes(&whole);
        let kept = self.searched(&words, &changes.readable);
        let all_capitals = !filing.description.chars().any(char::is_lowercase);

        let mut types = Vec::new();
        let mut rules = Vec::new();
        let mut listed_kinds = Vec::new();
        let (mut idle, mut unsure, mut skipped, mut passing, mut aside) =
            (None, None, None, None, None);
        for kind in &self.types {
            match self.look_for(kind, &kept, &whole, changes.no_building, all_capitals) {
                Found::Listed(found) => {
                    types.push(kind.id.clone());
                    listed_kinds.push(kind);
                    rules.extend(found);
                }
                Found::Idle(rule) => match kind.without_action {
                    WithoutAction::Review => idle = idle.or(Some(rule)),
                    WithoutAction::NotRelevant => skipped = skipped.or(Some(rule)),
                },
                Found::Unsure(rule) => unsure = unsure.or(Some(rule)),
                Found::Passing(rule) => passing = passing.or(Some(rule)),
                Found::SetAside(rule) => aside = aside.or(Some(rule)),
                Found::Absent => {}
            }
        }
        if !types.is_empty() {
            // A title claims nothing from words that describe a removal.
            let planned = self.searched(&words, &changes.set_aside);
            let title = title(&listed_kinds, shared, &planned, &whole, &filing.description);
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
        let hint = unsure.or_else(|| {
            self.types
                .iter()
                .find_map(|kind| first(&kept, &kind.file, "hints", &kind.hints))
        });
        if let Some(rule) = hint {
            return review(Doubt::UncertainType, rule);
        }
        let shared_rule = |list, phrases| first(&kept, &shared.file, list, phrases);
        if let Some(rule) = shared_rule("big_projects", &shared.big_projects) {
            return review(Doubt::BigProject, rule);
        }
        if let Some(rule) = changes.replaced {
            return review(Doubt::MayReplace, rule);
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

    fn changes(&self, whole: &Searched) -> Changes {
        let shared = &self.shared;
        let length = whole.words.len();

        let harmless = ranges(whole, &shared.not_removals);
        let removed: Vec<Range<usize>> = ranges(whole, &shared.removals)
            .into_iter()
            .filter(|found| !harmless.iter().any(|h| overlaps(h, found)))
            .map(|found| self.until_action(whole, found, Break::Stop))
            .collect();
        let no_building = ranges(whole, &shared.no_building);
        let unchanged: Vec<Range<usize>> = ranges(whole, &shared.no_change)
            .into_iter()
            .chain(no_building.iter().cloned())
            .map(|found| self.until_action(whole, found, Break::Comma))
            .collect();

        let mut set_aside = vec![false; length];
        for span in removed.iter().chain(&unchanged) {
            set_aside[span.clone()].fill(true);
        }

        // "Remove the old one and install a new one": what was removed counts.
        // The words that point back may sit inside the removal, when no known
        // action ends it.
        let planned = self.searched(whole.words, &set_aside);
        let said = ranges(whole, &shared.refers_back)
            .into_iter()
            .map(|found| found.start);
        let back_reference = said.chain(self.bare_action(&planned)).min();
        let mut readable = vec![false; length];
        for span in &unchanged {
            readable[span.clone()].fill(true);
        }
        for span in &removed {
            if back_reference.is_none_or(|at| at < span.start) {
                readable[span.clone()].fill(true);
            }
        }

        Changes {
            no_building: !no_building.is_empty(),
            replaced: self.replaced(whole, &planned, &removed),
            set_aside,
            readable,
        }
    }

    /// The sign that something of a type is removed and something takes its
    /// place: an action that brings a thing in, or "new" inside the removal.
    fn replaced(
        &self,
        whole: &Searched,
        planned: &Searched,
        removed: &[Range<usize>],
    ) -> Option<Rule> {
        let shared = &self.shared;
        let named_in = |span: &&Range<usize>| {
            self.types.iter().any(|kind| {
                let mut terms = kind.terms.iter().chain(&kind.hints);
                terms.any(|term| term.find(whole).any(|found| overlaps(&found, span)))
            })
        };
        let lost: Vec<&Range<usize>> = removed.iter().filter(named_in).collect();
        let from = lost.iter().map(|span| span.start).min()?;
        let brought = |p: &&Phrase| p.find(planned).any(|found| found.start > from);
        let called_new = |p: &&Phrase| {
            p.find(whole)
                .any(|found| lost.iter().any(|span| span.contains(&found.start)))
        };
        let (list, phrase) = match shared.replacing.iter().find(brought) {
            Some(phrase) => ("replacing", phrase),
            None => ("also_counts", shared.also_counts.iter().find(called_new)?),
        };
        Some(Rule::Phrase {
            file: shared.file.clone(),
            list,
            phrase: phrase.written.clone(),
        })
    }

    /// Where an action first has only "new" for an object, as in "install new",
    /// and so points back at something named before.
    fn bare_action(&self, text: &Searched) -> Option<usize> {
        let shared = &self.shared;
        ranges(text, &shared.actions)
            .into_iter()
            .filter(|action| {
                let mut at = action.end;
                let mut new = false;
                while let Some(word) = text.words.get(at) {
                    // "and" starts the next thing the filing says.
                    if word.before != Break::None || word.lower == "and" {
                        break;
                    }
                    if !text.is_small(at) {
                        return false;
                    }
                    new |= shared
                        .also_counts
                        .iter()
                        .any(|p| p.match_at(text, at).is_some());
                    at += 1;
                }
                new
            })
            .map(|action| action.start)
            .min()
    }

    /// The stretch from `opened` to where the next action begins, or to
    /// punctuation of at least `end`.
    fn until_action(&self, text: &Searched, opened: Range<usize>, end: Break) -> Range<usize> {
        let starts =
            |phrases: &[Phrase], at| phrases.iter().any(|p| p.match_at(text, at).is_some());
        let ends_here = |at: usize| {
            let punctuation = match text.words[at].before {
                Break::Stop => true,
                Break::Comma => end == Break::Comma,
                Break::None => false,
            };
            // Some action words more often name what is being removed.
            punctuation || (starts(&self.shared.actions, at) && !starts(&self.shared.removable, at))
        };
        let until = (opened.end..text.words.len()).find(|&at| ends_here(at));
        opened.start..until.unwrap_or(text.words.len())
    }

    fn look_for(
        &self,
        kind: &Kind,
        kept: &Searched,
        whole: &Searched,
        no_building: bool,
        all_capitals: bool,
    ) -> Found {
        let shared = &self.shared;
        let rule = |list, phrase: &Phrase| Rule::Phrase {
            file: kind.file.clone(),
            list,
            phrase: phrase.written.clone(),
        };
        let passing = ranges(kept, &kind.passing);
        let keep = ranges(kept, &kind.keep);
        let lead_ins = ranges(kept, &shared.passing_before);
        let support_leads = ranges(kept, &shared.in_support_of);
        let supports_at = |at| {
            shared
                .support_space
                .iter()
                .any(|p| p.match_at(kept, at).is_some())
        };
        let counts = |mention: &Range<usize>| {
            if keep.iter().any(|k| overlaps(k, mention)) {
                return true;
            }
            // A prep or recovery area is the space around the thing, not the thing.
            let supported = kept
                .words
                .get(mention.end)
                .is_some_and(|next| next.before == Break::None)
                && supports_at(mention.end);
            // "next to the existing ..." with only small words in between.
            let led_in = |lead: &Range<usize>| {
                lead.end <= mention.start && (lead.end..mention.start).all(|i| kept.is_small(i))
            };
            // "a recovery area to support ...": what is built is the area.
            let for_support_space = support_leads.iter().any(|lead| {
                let sentence = (0..lead.start)
                    .rev()
                    .find(|&i| kept.words[i].before == Break::Stop)
                    .unwrap_or(0);
                led_in(lead) && (sentence..lead.start).any(supports_at)
            });
            !supported
                && !for_support_space
                && !lead_ins.iter().any(led_in)
                && !passing.iter().any(|p| overlaps(p, mention))
        };

        let mut named = Vec::new();
        let mut in_passing = None;
        for term in &kind.terms {
            for mention in term.find(kept) {
                if counts(&mention) {
                    named.push((term, mention));
                } else {
                    in_passing = in_passing.or(Some(term));
                }
            }
        }
        // In capitals throughout, an everyday word cannot be told from a term.
        let unclear = |term: &Phrase| all_capitals && shared.everyday_words.contains(&term.written);
        let doubtful = named.iter().map(|&(term, _)| term).find(|t| unclear(t));
        named.retain(|(term, _)| !unclear(term));
        let Some(&(term, _)) = named.first() else {
            if let Some(term) = doubtful {
                return Found::Unsure(rule("terms", term));
            }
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
        let mut lists = Vec::new();
        if kind.actions.is_empty() {
            lists.push((&shared.file, "actions", &shared.actions));
            lists.push((&shared.file, "also_counts", &shared.also_counts));
        } else {
            lists.push((&kind.file, "actions", &kind.actions));
        }
        if !on_paper {
            lists.push((&kind.file, "adding", &kind.adding));
        }
        // With nothing being built, only what an action is directly about
        // counts: not what a new licence or specialty is for.
        let about_it = |action: Range<usize>| {
            !no_building
                || named.iter().any(|(_, mention)| {
                    let (from, to) = (
                        action.start.min(mention.start),
                        action.start.max(mention.start),
                    );
                    (from + 1..=to).all(|i| kept.words[i].before == Break::None)
                })
        };
        let action = lists.into_iter().find_map(|(file, list, phrases)| {
            let phrase = phrases.iter().find(|p| p.find(kept).any(about_it))?;
            Some(Rule::Phrase {
                file: file.clone(),
                list,
                phrase: phrase.written.clone(),
            })
        });
        match action {
            Some(action) => Found::Listed(vec![rule("terms", term), action]),
            None => Found::Idle(rule("terms", term)),
        }
    }
}

/// Every match of every phrase in a list.
fn ranges(text: &Searched, phrases: &[Phrase]) -> Vec<Range<usize>> {
    phrases.iter().flat_map(|p| p.find(text)).collect()
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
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
