mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Identifiers
// ------------------------------------------------------------------------

#[test]
fn parses_valid_kebab_case_identifiers() {
    for source in [
        "foo",
        "foo-bar",
        "red-green-blue",
        "parse-XML-document",
        "FOO-bar",
        "v2",
        "type-two",
    ] {
        let ident = Ident::parse(source).unwrap_or_else(|error| panic!("{source}: {error}"));
        assert_eq!(ident.name, source);
        assert!(!ident.escaped);
    }
}

#[test]
fn parses_escaped_identifiers() {
    for source in ["%variant", "%interface", "%u8"] {
        let ident = Ident::parse(source).unwrap();
        assert_eq!(ident.name, source.trim_start_matches('%'));
        assert!(ident.escaped);
        assert_eq!(ident.to_string(), source);
    }
}

#[test]
fn rejects_invalid_identifiers() {
    for source in [
        "", "%", "_foo", "foo_bar", "fooBar", "foo-", "-foo", "1foo", "foo--bar", "foo-1bar",
        "type-2",
    ] {
        assert!(Ident::parse(source).is_err(), "{source:?} should not parse");
    }
}

#[test]
fn every_keyword_requires_percent_escaping_as_an_identifier() {
    for keyword in [
        "as",
        "async",
        "bool",
        "borrow",
        "char",
        "constructor",
        "enum",
        "export",
        "f32",
        "f64",
        "flags",
        "from",
        "func",
        "future",
        "import",
        "include",
        "interface",
        "list",
        "map",
        "option",
        "own",
        "package",
        "record",
        "resource",
        "result",
        "s16",
        "s32",
        "s64",
        "s8",
        "static",
        "stream",
        "string",
        "tuple",
        "type",
        "u16",
        "u32",
        "u64",
        "u8",
        "use",
        "variant",
        "with",
        "world",
    ] {
        assert!(
            Ident::parse(keyword).is_err(),
            "bare keyword {keyword} should be rejected"
        );

        let escaped = format!("%{keyword}");
        let ident = Ident::parse(&escaped).expect("escaped keyword");
        assert_eq!(ident.name, keyword);
        assert!(ident.escaped);
    }
}

#[test]
fn identifiers_beginning_with_keyword_segments_are_not_keywords() {
    assert_eq!(ty("list-foo"), Type::Named(Ident::new("list-foo")));
    assert_eq!(ty("u8-bar"), Type::Named(Ident::new("u8-bar")));
    assert_eq!(ty("option-value"), Type::Named(Ident::new("option-value")));
}
