mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Package declarations
// ------------------------------------------------------------------------

#[test]
fn parses_root_package_with_semver_metadata() {
    let package = RootPackage::parse("package foo:bar@1.2.3-alpha.1+build.5;").expect("package");
    assert_eq!(
        package.name.segments,
        vec![Ident::new("foo"), Ident::new("bar")]
    );
    assert!(package.name.items.is_empty());
    let version = package.name.version.expect("version");
    assert_eq!((version.major, version.minor, version.patch), (1, 2, 3));
    assert_eq!(version.pre_release.as_deref(), Some("alpha.1"));
    assert_eq!(version.build.as_deref(), Some("build.5"));
}

#[test]
fn parses_nested_namespace_and_package_paths() {
    let path = parse_package_name("foo:bar:baz/quux@1.0.0").expect("package name");
    assert_eq!(
        path.segments,
        vec![Ident::new("foo"), Ident::new("bar"), Ident::new("baz")]
    );
    assert_eq!(path.items, vec![Ident::new("quux")]);
    assert_eq!(path.name().map(Ident::as_str), Some("quux"));
    assert!(path.is_qualified());
    assert_eq!(path.to_string(), "foo:bar:baz/quux@1.0.0");
    assert_eq!(
        path.identifiers().map(Ident::as_str).collect::<Vec<_>>(),
        vec!["foo", "bar", "baz", "quux"]
    );
}

#[test]
fn parses_full_file_with_nested_packages() {
    let parsed = file(SAMPLE);
    let package = parsed.package.as_ref().expect("root package");
    assert_eq!(
        package.name.segments,
        vec![Ident::new("local"), Ident::new("demo")]
    );
    assert_eq!(parsed.items.len(), 5);
    assert_eq!(parsed.interfaces().count(), 2);
    assert_eq!(parsed.worlds().count(), 1);

    let nested = parsed
        .items
        .iter()
        .find_map(|item| match item {
            WitItem::Package(package) => Some(package),
            _ => None,
        })
        .expect("nested package");
    assert_eq!(nested.name.to_string(), "local:other");
    assert_eq!(nested.items.len(), 1);
}

#[test]
fn parses_multiple_nested_packages_and_recursive_nesting() {
    let parsed = file(
        r#"
        package root:pkg;

        package root:first {
            interface a {}
            package root:deeper {
                world w {}
            }
        }

        package root:second {
            world w {}
        }
        "#,
    );

    assert_eq!(parsed.items.len(), 2);
    match &parsed.items[0] {
        WitItem::Package(first) => {
            assert_eq!(first.name.to_string(), "root:first");
            assert_eq!(first.items.len(), 2);
            assert!(matches!(first.items[1], WitItem::Package(_)));
        }
        other => panic!("expected package, got {other:?}"),
    }
}

#[test]
fn parses_documents_without_a_root_package() {
    let parsed = file(
        r#"
        use wasi:http/types as http;

        interface local {
            type t = u32;
        }

        world local-world {}
        "#,
    );

    assert!(parsed.package.is_none());
    assert_eq!(parsed.items.len(), 3);
    assert!(matches!(parsed.items[0], WitItem::Use(_)));
}

#[test]
fn parses_top_level_use_with_version_and_rename() {
    let parsed = file("use wasi:http/types@1.0.0 as http;");
    assert_eq!(parsed.items.len(), 1);

    match &parsed.items[0] {
        WitItem::Use(use_item) => {
            assert_eq!(use_item.path.to_string(), "wasi:http/types@1.0.0");
            assert_eq!(
                use_item.rename.as_ref().map(|rename| rename.name.as_str()),
                Some("http")
            );
        }
        other => panic!("expected top-level use, got {other:?}"),
    }
}

#[test]
fn empty_and_trivia_only_documents_are_valid() {
    assert_eq!(
        file(""),
        WitFile {
            package: None,
            items: Vec::new(),
        }
    );
    assert_eq!(
        file(" \n\t // comment\n /* block /* nested */ */ "),
        WitFile {
            package: None,
            items: Vec::new(),
        }
    );
}

#[test]
fn rejects_malformed_package_declarations() {
    assert!(parse_file("package foo:bar").is_err());
    assert!(parse_file("package foo:bar@01.0.0;").is_err());
    assert!(parse_file("package package:bar;").is_err());
    assert!(parse_file("package foo:;").is_err());
    assert!(parse_file("package local:demo; trailing garbage").is_err());
}
