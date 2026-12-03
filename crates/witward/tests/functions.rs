mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Functions
// ------------------------------------------------------------------------

#[test]
fn parses_function_signatures() {
    let parsed = interface(
        r#"
        interface i {
            none: func();
            one: func(x: u8);
            many: func(x: u8, y: string) -> u64;
        }
        "#,
    );

    assert_eq!(parsed.items.len(), 3);

    let none = item_function(&parsed.items[0]);
    assert_eq!(none.name, "none");
    assert!(none.ty.async_.is_none());
    assert!(matches!(none.ty.kind, FunctionKind::Func(_)));
    assert!(none.ty.params.params.is_empty());
    assert!(none.ty.result.is_none());

    let one = item_function(&parsed.items[1]);
    assert_eq!(one.ty.params.params.len(), 1);
    assert_eq!(one.ty.params.params[0].name, "x");
    assert_eq!(
        one.ty.params.params[0].ty,
        Type::Primitive(PrimitiveType::U8)
    );

    let many = item_function(&parsed.items[2]);
    assert_eq!(many.ty.params.params.len(), 2);
    assert_eq!(
        many.ty.result.as_ref().unwrap().ty,
        Type::Primitive(PrimitiveType::U64)
    );
}

#[test]
fn parses_async_functions_and_accessors() {
    let parsed = interface(
        r#"
        interface i {
            a: async func(x: u8);
            b: get() -> u64;
            c: set(value: u64);
        }
        "#,
    );

    let async_fn = item_function(&parsed.items[0]);
    assert!(async_fn.ty.async_.is_some());
    assert!(matches!(async_fn.ty.kind, FunctionKind::Func(_)));

    let getter = item_function(&parsed.items[1]);
    assert!(getter.ty.async_.is_none());
    assert!(matches!(getter.ty.kind, FunctionKind::Get(_)));

    let setter = item_function(&parsed.items[2]);
    assert!(matches!(setter.ty.kind, FunctionKind::Set(_)));
}

#[test]
fn parses_trailing_commas_in_function_parameters() {
    let parsed = interface("interface i { f: func(a: u8, b: string,); }");
    let function = item_function(&parsed.items[0]);
    assert_eq!(function.ty.params.params.len(), 2);
}

#[test]
fn rejects_malformed_functions() {
    for source in [
        "interface i { f: func(a u8); }",
        "interface i { f: func(a: u8,, b: u8); }",
        "interface i { f func(); }",
        "interface i { f: func(a:); }",
        "interface i { f: func();",
    ] {
        assert!(
            parse_interface(source).is_err(),
            "{source:?} should not parse"
        );
    }
}
