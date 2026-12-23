//! The claim the project rests on: equipment types live in `config/`, not in
//! code, and a mistake there is reported rather than skipped.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{filing, repo, rules};
use pp_core::Decision;
use pp_pipeline::config;

/// A copy of `config/` that is removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pp-config-{name}-{}", std::process::id()));
        fs::create_dir_all(dir.join("equipment")).unwrap();
        copy(&repo("config/shared.toml"), &dir.join("shared.toml"));
        for entry in fs::read_dir(repo("config/equipment")).unwrap() {
            let from = entry.unwrap().path();
            copy(
                &from,
                &dir.join("equipment").join(from.file_name().unwrap()),
            );
        }
        Self(dir)
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).unwrap();
    }

    fn error(&self) -> String {
        config::load(&self.0).unwrap_err().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Nothing to do if it cannot be removed; it is in the temp folder.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    fs::copy(from, to).unwrap();
}

const DUMMY: &str = r#"
id = "teleporters"
label = "Teleporters"
order = 6
terms = ["teleporter"]

[[titles]]
title = "New teleporter"
when = ["new .. teleporter"]
"#;

#[test]
fn a_new_type_needs_only_a_new_file() {
    let scratch = Scratch::new("dummy");
    scratch.write("equipment/teleporters.toml", DUMMY);
    let with_dummy = config::load(&scratch.0).unwrap();
    let sample = filing("Install a new teleporter and perform requisite renovations");

    assert!(!matches!(rules().sort(&sample), Decision::Listed { .. }));
    let Decision::Listed { types, title, .. } = with_dummy.sort(&sample) else {
        panic!("not listed");
    };
    assert_eq!(types, ["teleporters"]);
    assert_eq!(title, "New teleporter");
    let ids: Vec<_> = with_dummy
        .equipment_types()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(ids.last().map(String::as_str), Some("teleporters"));
}

#[test]
fn a_mistake_is_an_error_that_names_the_file() {
    for (name, text, expected) in [
        ("key", DUMMY.replace("terms", "tems"), "tems"),
        (
            "phrase",
            DUMMY.replace("\"teleporter\"]", "\"tele|porter\"]"),
            "|",
        ),
        (
            "syntax",
            DUMMY.replace("order = 6", "order ="),
            "teleporters.toml",
        ),
        ("order", DUMMY.replace("order = 6", "order = 1"), "order 1"),
        (
            "id",
            DUMMY.replace("\"teleporters\"", "\"mri\""),
            "already used",
        ),
        (
            "terms",
            DUMMY.replace("[\"teleporter\"]", "[]"),
            "terms is empty",
        ),
    ] {
        let scratch = Scratch::new(name);
        scratch.write("equipment/teleporters.toml", &text);
        let error = scratch.error();
        assert!(
            error.contains("teleporters.toml") || error.contains("mri.toml"),
            "{error}"
        );
        assert!(error.contains(expected), "{expected}: {error}");
    }
}

#[test]
fn a_file_that_would_be_skipped_is_an_error() {
    let scratch = Scratch::new("stray");
    scratch.write("equipment/teleporters.tom", DUMMY);
    assert!(scratch.error().contains("teleporters.tom"));
}

#[test]
fn the_shared_file_is_checked_too() {
    let shared = fs::read_to_string(repo("config/shared.toml")).unwrap();
    for (name, from, to, expected) in [
        ("phrase", "\"decertify\",", "\"de|certify\",", "|"),
        ("unmatchable", "\"net\",", "\"net new\",", "net new"),
        (
            "empty",
            "not_removals = [\"close to\", \"close proximity\"]",
            "not_removals = []",
            "not_removals is empty",
        ),
        (
            "blank",
            "everyday_words = [\"OR\", \"PET\"]",
            "everyday_words = [\"\"]",
            "everyday_words is empty",
        ),
    ] {
        assert!(shared.contains(from), "{from}");
        let scratch = Scratch::new(&format!("shared-{name}"));
        scratch.write("shared.toml", &shared.replacen(from, to, 1));
        let error = scratch.error();
        assert!(error.contains("shared.toml"), "{error}");
        assert!(error.contains(expected), "{expected}: {error}");
    }
}

/// The rules say which words matter; the code must not.
#[test]
fn no_equipment_term_appears_in_any_crates_source() {
    let mut terms = Vec::new();
    for entry in fs::read_dir(repo("config/equipment")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            let table: toml::Table = fs::read_to_string(path).unwrap().parse().unwrap();
            let list = table["terms"].as_array().unwrap();
            terms.extend(list.iter().map(|t| t.as_str().unwrap().to_string()));
        }
    }

    let mut sources = Vec::new();
    for member in fs::read_dir(repo("crates")).unwrap() {
        rust_files(&member.unwrap().path().join("src"), &mut sources);
    }
    assert!(sources.len() > 10, "{sources:?}");
    for path in sources {
        let text = fs::read_to_string(&path).unwrap();
        // Tests may name equipment; they come last in each file.
        let code = text.split("#[cfg(test)]").next().unwrap();
        let words: Vec<&str> = code.split(|c: char| !c.is_alphanumeric()).collect();
        for term in &terms {
            let parts: Vec<&str> = term.split([' ', '-']).collect();
            let found = words.windows(parts.len()).any(|window| {
                window.iter().zip(&parts).all(|(word, part)| {
                    // The same rule as in the config files: capitals are exact.
                    if part.chars().all(|c| c.is_uppercase()) && part.len() > 1 {
                        word == part
                    } else {
                        word.eq_ignore_ascii_case(part)
                    }
                })
            });
            assert!(!found, "{term:?} is in {}", path.display());
        }
    }
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}
