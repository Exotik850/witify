#![cfg(feature = "serde")]

mod common;

use common::*;
use serde_json::{Value, json};
use witward::*;

fn assert_no_parser_markers(value: &Value) {
    match value {
        Value::Object(fields) => {
            for (name, value) in fields {
                assert!(
                    !name.starts_with('_'),
                    "parser marker `{name}` leaked into serialized data"
                );
                assert_no_parser_markers(value);
            }
        }
        Value::Array(items) => items.iter().for_each(assert_no_parser_markers),
        _ => {}
    }
}

#[test]
fn serializes_only_parsed_data() {
    let file = file(SAMPLE);
    let value = serde_json::to_value(&file).expect("AST should serialize");

    assert_no_parser_markers(&value);

    let json = value.to_string();
    assert!(
        !json.contains("\"cases\":[]"),
        "variant cases are data and must be serialized"
    );
}

#[test]
fn serializes_marker_only_variants_without_payloads() {
    assert_eq!(
        serde_json::to_value(FunctionKind::Func(())).unwrap(),
        json!("Func")
    );
    assert_eq!(
        serde_json::to_value(ResourceBody::Empty(())).unwrap(),
        json!("Empty")
    );
    assert_eq!(
        serde_json::to_value(Direction::Import(())).unwrap(),
        json!("Import")
    );
}

#[test]
fn serde_round_trips_the_ast() {
    let file = file(SAMPLE);
    let json = serde_json::to_string(&file).expect("AST should serialize");
    let deserialized: WitFile = serde_json::from_str(&json).expect("AST should deserialize");

    assert_eq!(file, deserialized);
}
