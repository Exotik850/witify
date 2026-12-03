mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Worlds
// ------------------------------------------------------------------------

#[test]
fn parses_world_imports_and_exports() {
    let parsed = world(
        r#"
        world w {
            import plain-path;
            import named-interface: interface {
                log: func(message: string);
            }
            import callback: func(a: u8) -> string;
            import aliased-interface: wasi:http/handler;

            @external-id("external")
            export external-function: func();

            export wasi:http/handler;
            export aliased-export: wasi:http/handler;
        }
        "#,
    );

    assert_eq!(parsed.items.len(), 7);

    let import_path = import_export(&parsed.items[0]);
    assert!(matches!(import_path.direction, Direction::Import(_)));
    assert!(matches!(import_path.item, ImportExportItem::Path(_)));

    let import_interface = named_import(import_export(&parsed.items[1]));
    assert_eq!(import_interface.name, "named-interface");
    assert!(matches!(import_interface.ty, ExternType::Interface(_)));

    let import_function = named_import(import_export(&parsed.items[2]));
    assert_eq!(import_function.name, "callback");
    assert!(matches!(import_function.ty, ExternType::Function(_)));

    let import_alias = named_import(import_export(&parsed.items[3]));
    assert_eq!(import_alias.name, "aliased-interface");
    assert!(matches!(import_alias.ty, ExternType::Path(_)));

    assert!(parsed.items[4].external_id.is_some());
    let export_function = named_import(import_export(&parsed.items[4]));
    assert!(matches!(export_function.ty, ExternType::Function(_)));

    let export_path = import_export(&parsed.items[5]);
    assert!(matches!(export_path.direction, Direction::Export(_)));
    assert!(matches!(export_path.item, ImportExportItem::Path(_)));

    let export_alias = named_import(import_export(&parsed.items[6]));
    assert_eq!(export_alias.name, "aliased-export");
    assert!(matches!(export_alias.ty, ExternType::Path(_)));
}

#[test]
fn parses_world_use_type_include_and_gates() {
    let parsed = world(
        r#"
        @since(version = 1.0.0)
        world w {
            use foo.{bar};
            type local = u32;
            include base;
            include other with { a as b, c as d };
        }
        "#,
    );

    assert_eq!(parsed.name, "w");
    assert_eq!(parsed.gates.len(), 1);
    assert_eq!(parsed.items.len(), 4);

    assert!(matches!(parsed.items[0].kind, WorldItemKind::Use(_)));
    assert!(matches!(parsed.items[1].kind, WorldItemKind::Type(_)));

    let base = match &parsed.items[2].kind {
        WorldItemKind::Include(include) => include,
        other => panic!("expected include, got {other:?}"),
    };
    assert_eq!(base.path.to_string(), "base");
    assert!(base.with.is_none());

    let other = match &parsed.items[3].kind {
        WorldItemKind::Include(include) => include,
        other => panic!("expected include, got {other:?}"),
    };
    assert_eq!(other.path.to_string(), "other");
    let with = other.with.as_ref().expect("with clause");
    assert_eq!(with.renames.len(), 2);
    assert_eq!(with.renames[0].from, "a");
    assert_eq!(with.renames[0].to, "b");
    assert_eq!(with.renames[1].from, "c");
    assert_eq!(with.renames[1].to, "d");
}

#[test]
fn distinguishes_qualified_paths_from_plain_names_and_namespaces() {
    let parsed = world(
        r#"
        world w {
            import wasi:keyvalue/store;
            import one: wasi:keyvalue/store;
            import two: store;
        }
        "#,
    );

    assert!(matches!(
        import_export(&parsed.items[0]).item,
        ImportExportItem::Path(_)
    ));

    let one = named_import(import_export(&parsed.items[1]));
    assert_eq!(one.name, "one");
    assert!(matches!(one.ty, ExternType::Path(_)));

    let two = named_import(import_export(&parsed.items[2]));
    assert_eq!(two.name, "two");
    let ExternType::Path(path) = &two.ty else {
        panic!("expected path extern type");
    };
    assert_eq!(path.path.to_string(), "store");
}

#[test]
fn parses_world_gates_and_external_ids_on_imports() {
    let parsed = world(
        r#"
        world w {
            @since(version = 1.0.0)
            @external-id("db")
            import users: wasi:keyvalue/store;
        }
        "#,
    );

    assert_eq!(parsed.items[0].gates.len(), 1);
    assert_eq!(
        parsed.items[0].external_id.as_ref().unwrap().value.value,
        "db"
    );
}

#[test]
fn parses_empty_worlds() {
    let parsed = world("world empty {}");
    assert_eq!(parsed.name, "empty");
    assert!(parsed.items.is_empty());
}

#[test]
fn rejects_malformed_worlds() {
    for source in [
        "world w {",
        "world w { import foo: func() }",
        "world w { import foo: func();",
        "world w { include foo with { a b }; }",
        "world w { export ; }",
        "world w { import foo: interface { f: func(); }",
    ] {
        assert!(parse_world(source).is_err(), "{source:?} should not parse");
    }
}
