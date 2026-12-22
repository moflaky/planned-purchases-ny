//! The contract, tested against the files the web tests also read.

use jsonschema::Validator;
use pp_core::{ProjectsFile, Stage, Violation};
use serde_json::Value;

const SCHEMA: &str = include_str!("../../../contract/projects.schema.json");
const SAMPLE: &str = include_str!("../../../fixtures/projects.sample.json");
const CASES: &str = include_str!("../../../fixtures/contract-cases.json");

fn json(text: &str) -> Value {
    serde_json::from_str(text).expect("valid JSON")
}

fn schema() -> Validator {
    jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&json(SCHEMA))
        .expect("valid schema")
}

/// The Rust side of the contract: parse into the types, then check the rules.
fn accept(value: Value) -> Result<ProjectsFile, String> {
    let file: ProjectsFile = serde_json::from_value(value).map_err(|e| e.to_string())?;
    file.validate().map_err(|v| format!("{v:?}"))?;
    Ok(file)
}

/// Applies one broken-variant case to a copy of the sample.
fn broken(case: &Value) -> Value {
    let mut document = json(SAMPLE);
    let path = case["path"].as_str().expect("path");
    let (parent, key) = path.rsplit_once('/').expect("path starts with /");
    let target = document.pointer_mut(parent).expect("parent exists");
    match (case["op"].as_str(), target) {
        (Some("set"), Value::Object(map)) => {
            map.insert(key.to_string(), case["value"].clone());
        }
        (Some("set"), Value::Array(items)) => {
            items[key.parse::<usize>().expect("index")] = case["value"].clone();
        }
        (Some("remove"), Value::Object(map)) => {
            assert!(map.remove(key).is_some(), "nothing to remove at {path}");
        }
        _ => panic!("unsupported case: {case}"),
    }
    document
}

#[test]
fn the_sample_passes_the_schema_and_the_rust_types() {
    let value = json(SAMPLE);
    let errors: Vec<String> = schema()
        .iter_errors(&value)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    accept(value).expect("sample is accepted");
}

#[test]
fn writing_the_sample_back_gives_the_same_json() {
    let file = accept(json(SAMPLE)).expect("sample is accepted");
    assert_eq!(serde_json::to_value(&file).unwrap(), json(SAMPLE));
}

#[test]
fn every_broken_variant_is_rejected_where_expected() {
    let schema = schema();
    for case in json(CASES).as_array().expect("a list of cases") {
        let name = &case["name"];
        let document = broken(case);
        let schema_rejects = !schema.is_valid(&document);
        match case["rejected_by"].as_str() {
            Some("schema") => assert!(schema_rejects, "schema accepted: {name}"),
            // Cross-field rules are beyond the schema; only `validate` sees them.
            Some("rules") => assert!(!schema_rejects, "schema rejected: {name}"),
            other => panic!("unknown rejected_by {other:?} in {name}"),
        }
        assert!(accept(document).is_err(), "Rust accepted: {name}");
    }
}

#[test]
fn every_property_in_the_schema_is_required() {
    let schema = json(SCHEMA);
    let definitions = schema["$defs"].as_object().unwrap().values();
    for object in definitions.chain([&schema]) {
        let Some(properties) = object["properties"].as_object() else {
            continue;
        };
        assert_eq!(object["additionalProperties"], false);
        let required = object["required"].as_array().unwrap();
        assert_eq!(required.len(), properties.len(), "{object}");
    }
}

#[test]
fn the_sample_covers_the_awkward_shapes() {
    let file = accept(json(SAMPLE)).expect("sample is accepted");
    let has = |test: fn(&pp_core::Project) -> bool| file.projects.iter().any(test);

    assert!(has(|p| p.county.is_none()));
    assert!(has(|p| p.cost_usd.is_none()));
    assert!(has(|p| p.types.len() == 2));
    assert!(has(
        |p| p.stage_label == pp_core::StageLabel::ConditionallyApproved
    ));
    assert!(has(|p| p.stage == Stage::Review));
    assert!(has(|p| p.stage == Stage::Approved));
    assert!(has(|p| p.stage == Stage::Construction));
    assert!(has(|p| p.county.as_deref() == Some("Kings")));
    assert!(file.closed_ids.len() >= 2);
}

#[test]
fn validate_reports_each_broken_rule_at_once() {
    let mut file = accept(json(SAMPLE)).expect("sample is accepted");
    file.schema_version = 2;
    file.projects[0].types = vec!["no-such-type".to_string()];
    file.projects[1].id = file.projects[0].id.clone();
    file.projects[2].types.clear();
    file.projects[3].stage = Stage::Review;
    file.closed_ids.push(file.projects[4].id.clone());

    let project = |i: usize| file.projects[i].id.clone();
    assert_eq!(
        file.validate(),
        Err(vec![
            Violation::WrongSchemaVersion(2),
            Violation::UnknownType {
                project: project(0),
                type_id: "no-such-type".to_string(),
            },
            Violation::DuplicateProjectId(project(1)),
            Violation::NoTypes {
                project: project(2),
            },
            Violation::StageMismatch {
                project: project(3),
            },
            Violation::ListedAndClosed(project(4)),
        ])
    );
}

#[test]
fn validate_reports_blank_and_repeated_values() {
    let mut file = accept(json(SAMPLE)).expect("sample is accepted");
    file.equipment_types[0].label = " ".to_string();
    file.equipment_types.push(file.equipment_types[1].clone());
    file.closed_ids.push(file.closed_ids[0].clone());
    file.projects[0].city = Some(String::new());
    let repeated = file.projects[2].types[0].clone();
    file.projects[2].types.push(repeated.clone());

    assert_eq!(
        file.validate(),
        Err(vec![
            Violation::Blank {
                owner: "equipment type 0".to_string(),
                field: "label",
            },
            Violation::DuplicateTypeId(file.equipment_types[1].id.clone()),
            Violation::DuplicateClosedId(file.closed_ids[0].clone()),
            Violation::Blank {
                owner: "project 0".to_string(),
                field: "city",
            },
            Violation::RepeatedType {
                project: file.projects[2].id.clone(),
                type_id: repeated,
            },
        ])
    );
}
