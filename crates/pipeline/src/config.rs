//! Reads the sorting rules from a config folder:
//! `shared.toml` and one file per type in `equipment/`.

use std::fs;
use std::path::{Path, PathBuf};

use pp_core::{ConfigError, RuleSet};
use serde::de::DeserializeOwned;

/// The rules in `dir`. Every mistake is an error that names its file, so a rule
/// is never skipped quietly.
pub fn load(dir: &Path) -> Result<RuleSet, ConfigError> {
    let shared = parse(&dir.join("shared.toml"))?;

    let equipment = dir.join("equipment");
    let cannot_list = |cause: std::io::Error| error(&equipment, cause.to_string());
    let mut paths: Vec<PathBuf> = fs::read_dir(&equipment)
        .map_err(cannot_list)?
        .map(|entry| entry.map(|e| e.path()).map_err(cannot_list))
        .collect::<Result<_, _>>()?;
    // Directory order varies between systems; errors should not.
    paths.sort();

    let mut types = Vec::new();
    for path in paths {
        if path.file_name().is_some_and(|name| name == "README.md") {
            continue;
        }
        // A file saved as `mri.tom` must not just vanish from the site.
        if path.extension().is_none_or(|ext| ext != "toml") {
            return Err(error(&path, "only .toml files and README.md belong here"));
        }
        types.push(parse(&path)?);
    }
    RuleSet::new(shared, types)
}

fn parse<T: DeserializeOwned>(path: &Path) -> Result<(String, T), ConfigError> {
    let text = fs::read_to_string(path).map_err(|cause| error(path, cause.to_string()))?;
    let spec = toml::from_str(&text).map_err(|cause| error(path, cause.to_string()))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok((name.into_owned(), spec))
}

fn error(path: &Path, problem: impl Into<String>) -> ConfigError {
    ConfigError {
        file: path.display().to_string(),
        problem: problem.into(),
    }
}
