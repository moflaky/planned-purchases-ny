//! The published file, `projects.json`. The same shape is described by
//! `contract/projects.schema.json` and `web/src/contract.ts`; tests on both
//! sides read the same sample, so a change here has to be made there too.

use std::collections::HashSet;
use std::fmt;
use std::num::NonZeroU64;

use serde::{Deserialize, Deserializer, Serialize};

use crate::{Date, Stage, StageLabel, UtcTimestamp};

/// The version of the file's shape that this code writes.
pub const SCHEMA_VERSION: u32 = 1;

/// The whole of `projects.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectsFile {
    pub schema_version: u32,
    pub generated_at: UtcTimestamp,
    pub source_updated_at: UtcTimestamp,
    pub equipment_types: Vec<EquipmentType>,
    pub projects: Vec<Project>,
    pub closed_ids: Vec<String>,
}

/// One filter choice. The list comes from the config files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentType {
    pub id: String,
    pub label: String,
}

/// One open filing that sorted into at least one equipment type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub types: Vec<String>,
    pub facility: String,
    // Serde normally lets an `Option` field be left out entirely. The contract
    // requires the key, with `null` for "no value"; naming a deserializer
    // turns that default off.
    #[serde(deserialize_with = "present")]
    pub city: Option<String>,
    #[serde(deserialize_with = "present")]
    pub county: Option<String>,
    pub stage: Stage,
    pub stage_label: StageLabel,
    #[serde(deserialize_with = "present")]
    pub cost_usd: Option<NonZeroU64>,
    pub received_on: Date,
    pub status_on: Date,
    pub description: String,
}

fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// A rule that the types above cannot express on their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    WrongSchemaVersion(u32),
    NoTypes { project: String },
    UnknownType { project: String, type_id: String },
    DuplicateProjectId(String),
    ListedAndClosed(String),
    StageMismatch { project: String },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongSchemaVersion(found) => {
                write!(f, "schema_version is {found}, expected {SCHEMA_VERSION}")
            }
            Self::NoTypes { project } => write!(f, "project {project} has no types"),
            Self::UnknownType { project, type_id } => {
                write!(f, "project {project} has unknown type {type_id:?}")
            }
            Self::DuplicateProjectId(id) => write!(f, "project id {id} appears twice"),
            Self::ListedAndClosed(id) => write!(f, "{id} is in both projects and closed_ids"),
            Self::StageMismatch { project } => {
                write!(f, "project {project} has a stage_label from another stage")
            }
        }
    }
}

impl ProjectsFile {
    /// Checks the rules that span several fields. Returns every violation
    /// found, so one run shows the whole problem.
    pub fn validate(&self) -> Result<(), Vec<Violation>> {
        let mut violations = Vec::new();

        if self.schema_version != SCHEMA_VERSION {
            violations.push(Violation::WrongSchemaVersion(self.schema_version));
        }

        // These sets borrow the strings in `self`; nothing is copied.
        let known_types: HashSet<&str> =
            self.equipment_types.iter().map(|t| t.id.as_str()).collect();
        let closed: HashSet<&str> = self.closed_ids.iter().map(String::as_str).collect();
        let mut seen: HashSet<&str> = HashSet::new();

        for project in &self.projects {
            if !seen.insert(&project.id) {
                violations.push(Violation::DuplicateProjectId(project.id.clone()));
            }
            if closed.contains(project.id.as_str()) {
                violations.push(Violation::ListedAndClosed(project.id.clone()));
            }
            if project.types.is_empty() {
                violations.push(Violation::NoTypes {
                    project: project.id.clone(),
                });
            }
            for type_id in &project.types {
                if !known_types.contains(type_id.as_str()) {
                    violations.push(Violation::UnknownType {
                        project: project.id.clone(),
                        type_id: type_id.clone(),
                    });
                }
            }
            if project.stage_label.stage() != project.stage {
                violations.push(Violation::StageMismatch {
                    project: project.id.clone(),
                });
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}
