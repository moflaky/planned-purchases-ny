//! What the config files hold, and the checks that turn them into a
//! [`RuleSet`]. Reading and parsing the files is the caller's job.

use std::fmt;

use serde::Deserialize;

use super::phrase::Phrase;
use crate::EquipmentType;

/// The shared file: wording that is not about one equipment type.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedSpec {
    pub ownership_change: Vec<String>,
    pub removals: Vec<String>,
    pub not_removals: Vec<String>,
    pub removable: Vec<String>,
    pub refers_back: Vec<String>,
    pub replacing: Vec<String>,
    pub no_change: Vec<String>,
    pub no_building: Vec<String>,
    pub actions: Vec<String>,
    pub also_counts: Vec<String>,
    pub small_words: Vec<String>,
    pub everyday_words: Vec<String>,
    pub glued_words: Vec<String>,
    pub support_space: Vec<String>,
    pub in_support_of: Vec<String>,
    pub passing_before: Vec<String>,
    pub other_kinds: Vec<String>,
    pub equipment_words: Vec<String>,
    pub big_projects: Vec<String>,
    pub title_openings: Vec<String>,
    pub name_ends: Vec<String>,
}

/// One equipment type's file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeSpec {
    pub id: String,
    pub label: String,
    /// Where the type comes in the filter list.
    pub order: u32,
    pub terms: Vec<String>,
    #[serde(default)]
    pub passing: Vec<String>,
    #[serde(default)]
    pub keep: Vec<String>,
    #[serde(default)]
    pub hints: Vec<String>,
    /// Replaces the shared `actions` and `also_counts` for this type.
    #[serde(default)]
    pub actions: Vec<String>,
    /// Count like actions, except when the move is only on paper.
    #[serde(default)]
    pub adding: Vec<String>,
    #[serde(default)]
    pub paper_moves: Vec<String>,
    #[serde(default)]
    pub without_action: WithoutAction,
    #[serde(default)]
    pub titles: Vec<TitleSpec>,
}

/// What it means when a type is named but nothing is being done to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum WithoutAction {
    #[default]
    #[serde(rename = "review")]
    Review,
    #[serde(rename = "not relevant")]
    NotRelevant,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleSpec {
    pub title: String,
    pub when: Vec<String>,
    /// Wording anywhere in the filing that rules this title out.
    #[serde(default)]
    pub unless: Vec<String>,
}

/// A mistake in a config file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub file: String,
    pub problem: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.problem)
    }
}

impl std::error::Error for ConfigError {}

/// Every rule, checked and ready to sort with.
#[derive(Debug)]
pub struct RuleSet {
    pub(super) shared: Shared,
    pub(super) types: Vec<Kind>,
}

#[derive(Debug)]
pub(super) struct Shared {
    pub file: String,
    pub ownership_change: Vec<Phrase>,
    pub removals: Vec<Phrase>,
    pub not_removals: Vec<Phrase>,
    pub removable: Vec<Phrase>,
    pub refers_back: Vec<Phrase>,
    pub replacing: Vec<Phrase>,
    pub no_change: Vec<Phrase>,
    pub no_building: Vec<Phrase>,
    pub actions: Vec<Phrase>,
    pub also_counts: Vec<Phrase>,
    pub small_words: Vec<String>,
    pub everyday_words: Vec<String>,
    pub glued_words: Vec<String>,
    pub support_space: Vec<Phrase>,
    pub in_support_of: Vec<Phrase>,
    pub passing_before: Vec<Phrase>,
    pub other_kinds: Vec<Phrase>,
    pub equipment_words: Vec<Phrase>,
    pub big_projects: Vec<Phrase>,
    pub title_openings: Vec<String>,
    pub name_ends: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Kind {
    pub file: String,
    pub id: String,
    pub label: String,
    pub terms: Vec<Phrase>,
    pub passing: Vec<Phrase>,
    pub keep: Vec<Phrase>,
    pub hints: Vec<Phrase>,
    pub actions: Vec<Phrase>,
    pub adding: Vec<Phrase>,
    pub paper_moves: Vec<Phrase>,
    pub without_action: WithoutAction,
    pub titles: Vec<Title>,
}

#[derive(Debug)]
pub(super) struct Title {
    pub title: String,
    pub when: Vec<Phrase>,
    pub unless: Vec<Phrase>,
}

impl RuleSet {
    /// Checks the parsed files. Each comes with its file name, so that an error
    /// can say where to look.
    pub fn new(
        shared: (String, SharedSpec),
        mut types: Vec<(String, TypeSpec)>,
    ) -> Result<Self, ConfigError> {
        let shared = compile_shared(shared)?;
        if types.is_empty() {
            return Err(ConfigError {
                file: shared.file,
                problem: "there are no equipment type files".into(),
            });
        }
        types.sort_by_key(|(_, spec)| spec.order);
        for (i, (file, spec)) in types.iter().enumerate() {
            let earlier = &types[..i];
            let clash = |problem: String| ConfigError {
                file: file.clone(),
                problem,
            };
            if let Some((other, _)) = earlier.iter().find(|(_, s)| s.id == spec.id) {
                return Err(clash(format!(
                    "id {:?} is already used in {other}",
                    spec.id
                )));
            }
            if let Some((other, _)) = earlier.iter().find(|(_, s)| s.order == spec.order) {
                return Err(clash(format!(
                    "order {} is already used in {other}",
                    spec.order
                )));
            }
        }
        let types = types
            .into_iter()
            .map(compile_type)
            .collect::<Result<_, _>>()?;
        Ok(Self { shared, types })
    }

    /// The filter choices for the published file, in order.
    pub fn equipment_types(&self) -> Vec<EquipmentType> {
        self.types
            .iter()
            .map(|kind| EquipmentType {
                id: kind.id.clone(),
                label: kind.label.clone(),
            })
            .collect()
    }
}

/// Parses one list, naming the file and the list if a phrase is wrong.
fn phrases(file: &str, list: &str, written: &[String]) -> Result<Vec<Phrase>, ConfigError> {
    written
        .iter()
        .map(|text| {
            Phrase::parse(text).map_err(|problem| ConfigError {
                file: file.to_string(),
                problem: format!("in {list}, {problem}"),
            })
        })
        .collect()
}

fn compile_shared((file, spec): (String, SharedSpec)) -> Result<Shared, ConfigError> {
    let wrong = |problem: String| ConfigError {
        file: file.clone(),
        problem,
    };
    // Every shared list is in use, so an empty one is a rule gone missing.
    let filled = |name: &str, written: &[String]| {
        if written.iter().all(|entry| !entry.trim().is_empty()) && !written.is_empty() {
            Ok(())
        } else {
            Err(wrong(format!("{name} is empty or has a blank entry")))
        }
    };
    let list = |name: &str, written: &[String]| {
        filled(name, written)?;
        phrases(&file, name, written)
    };
    // These are compared with one word at a time.
    let single = |name: &str, written: &[String]| {
        filled(name, written)?;
        match written
            .iter()
            .find(|w| !w.chars().all(char::is_alphanumeric))
        {
            Some(bad) => Err(wrong(format!(
                "in {name}, {bad:?} is not one word, so it can never match"
            ))),
            None => Ok(()),
        }
    };
    let lowercase = |name: &str, written: &[String]| {
        single(name, written)?;
        Ok(written.iter().map(|w| w.to_lowercase()).collect())
    };
    single("everyday_words", &spec.everyday_words)?;
    filled("title_openings", &spec.title_openings)?;
    Ok(Shared {
        ownership_change: list("ownership_change", &spec.ownership_change)?,
        removals: list("removals", &spec.removals)?,
        not_removals: list("not_removals", &spec.not_removals)?,
        removable: list("removable", &spec.removable)?,
        refers_back: list("refers_back", &spec.refers_back)?,
        replacing: list("replacing", &spec.replacing)?,
        no_change: list("no_change", &spec.no_change)?,
        no_building: list("no_building", &spec.no_building)?,
        actions: list("actions", &spec.actions)?,
        also_counts: list("also_counts", &spec.also_counts)?,
        small_words: lowercase("small_words", &spec.small_words)?,
        glued_words: lowercase("glued_words", &spec.glued_words)?,
        name_ends: lowercase("name_ends", &spec.name_ends)?,
        support_space: list("support_space", &spec.support_space)?,
        in_support_of: list("in_support_of", &spec.in_support_of)?,
        passing_before: list("passing_before", &spec.passing_before)?,
        other_kinds: list("other_kinds", &spec.other_kinds)?,
        equipment_words: list("equipment_words", &spec.equipment_words)?,
        big_projects: list("big_projects", &spec.big_projects)?,
        everyday_words: spec.everyday_words,
        title_openings: spec.title_openings,
        file,
    })
}

fn compile_type((file, spec): (String, TypeSpec)) -> Result<Kind, ConfigError> {
    let wrong = |problem: &str| ConfigError {
        file: file.clone(),
        problem: problem.to_string(),
    };
    let lowercase_id = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if spec.id.is_empty() || !spec.id.chars().all(lowercase_id) {
        return Err(wrong("id must be small letters, digits and hyphens"));
    }
    if spec.label.trim().is_empty() {
        return Err(wrong("label is blank"));
    }
    if spec.terms.is_empty() {
        return Err(wrong("terms is empty, so this type would never match"));
    }
    // Either of these alone would be a rule that silently does nothing.
    if !spec.paper_moves.is_empty() && spec.adding.is_empty() {
        return Err(wrong("paper_moves only affects adding, which is empty"));
    }
    if !spec.keep.is_empty() && spec.passing.is_empty() {
        return Err(wrong("keep only affects passing, which is empty"));
    }
    let list = |name: &str, written: &[String]| phrases(&file, name, written);
    let mut titles = Vec::new();
    for title in &spec.titles {
        if title.title.trim().is_empty() || title.when.is_empty() {
            return Err(wrong("every [[titles]] entry needs a title and a when"));
        }
        titles.push(Title {
            title: title.title.clone(),
            when: list("titles", &title.when)?,
            unless: list("titles", &title.unless)?,
        });
    }
    Ok(Kind {
        terms: list("terms", &spec.terms)?,
        passing: list("passing", &spec.passing)?,
        keep: list("keep", &spec.keep)?,
        hints: list("hints", &spec.hints)?,
        actions: list("actions", &spec.actions)?,
        adding: list("adding", &spec.adding)?,
        paper_moves: list("paper_moves", &spec.paper_moves)?,
        without_action: spec.without_action,
        titles,
        id: spec.id,
        label: spec.label,
        file,
    })
}
