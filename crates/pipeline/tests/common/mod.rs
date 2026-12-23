use std::path::PathBuf;

use pp_core::{Date, Filing, RuleSet, Status};
use pp_pipeline::config;

pub fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

pub fn rules() -> RuleSet {
    config::load(&repo("config")).unwrap()
}

/// A filing with nothing but a description.
#[allow(dead_code)] // Not every test binary needs one.
pub fn filing(description: &str) -> Filing {
    let day = Date::try_from("2025-01-02".to_string()).unwrap();
    Filing {
        id: "900001".into(),
        facility: "Example Hospital (made up)".into(),
        city: None,
        county: None,
        status: Status::Closed,
        cost_usd: None,
        received_on: day,
        status_on: day,
        application: Default::default(),
        description: description.into(),
        original_description: description.into(),
    }
}
