mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Interfaces and use items
// ------------------------------------------------------------------------

#[test]
fn parses_interface_gates_and_external_ids() {
    let parsed = interface(
        r#"
        @unstable(feature = experimental)
        interface i {
            @since(version = 1.0.0)
            @external-id("f")
            f: func();
        }
        "#,
    );

    assert_eq!(parsed.gates.len(), 1);
    assert!(matches!(parsed.gates[0], FeatureGate::Unstable(_)));
    assert_eq!(parsed.items[0].gates.len(), 1);
    assert_eq!(
        parsed.items[0].external_id.as_ref().unwrap().value.value,
        "f"
    );
}

#[test]
fn parses_use_items_with_renames_and_trailing_comma() {
    let parsed = interface(
        r#"
        interface i {
            use foo.{a, b as bee, c,};
            use wasi:http/types@1.0.0.{request as req, response};
        }
        "#,
    );

    let first = item_use(&parsed.items[0]);
    assert_eq!(first.path.to_string(), "foo");
    assert_eq!(first.names.len(), 3);
    assert_eq!(first.names[0].name, "a");
    assert!(first.names[0].rename.is_none());
    assert_eq!(
        first.names[1]
            .rename
            .as_ref()
            .map(|rename| rename.name.as_str()),
        Some("bee")
    );

    let second = item_use(&parsed.items[1]);
    assert_eq!(second.path.to_string(), "wasi:http/types@1.0.0");
    assert_eq!(second.names.len(), 2);
    assert_eq!(
        second.names[0]
            .rename
            .as_ref()
            .map(|rename| rename.name.as_str()),
        Some("req")
    );
}

#[test]
fn parses_empty_interfaces() {
    let parsed = interface("interface empty {}");
    assert_eq!(parsed.name, "empty");
    assert!(parsed.items.is_empty());
    assert!(parsed.gates.is_empty());
}

#[test]
fn rejects_malformed_interface_items() {
    for source in [
        "interface i {",
        "interface i { type t = ; }",
        "interface i { record r { a: } }",
        "interface i { variant v { a( ) } }",
        "interface i { use foo.{a as}; }",
        "interface i { resource r { constructor(; } }",
        "interface i { @since(version = ) f: func(); }",
    ] {
        assert!(
            parse_interface(source).is_err(),
            "{source:?} should not parse"
        );
    }
}
