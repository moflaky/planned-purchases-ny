//! Record types shared by every data source, and the rules of the published file.
//!
//! This crate never touches the network or the file system, so all of it can be
//! tested with plain values.

pub mod contract;
pub mod filing;
pub mod sorting;
pub mod source;
pub mod stage;
pub mod time_text;

pub use contract::{EquipmentType, Project, ProjectsFile, SCHEMA_VERSION, Violation};
pub use filing::{Application, Filing, Status};
pub use sorting::{ConfigError, Decision, Doubt, Exclusion, Rule, RuleSet};
pub use source::{Batch, LeftOut, LeftOutReason, Source, UnknownValue};
pub use stage::{Stage, StageLabel};
pub use time_text::{Date, UtcTimestamp};
