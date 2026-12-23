//! Sorting: whether a filing belongs on the site, under which equipment types,
//! and with what title. Every word it looks for comes from the config files.

mod config;
mod decide;
mod phrase;
mod title;
mod words;

pub use config::{ConfigError, RuleSet, SharedSpec, TitleSpec, TypeSpec, WithoutAction};
pub use decide::{Decision, Doubt, Exclusion, Rule};
