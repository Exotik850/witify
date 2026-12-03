mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Types
// ------------------------------------------------------------------------

#[test]
fn parses_all_primitive_types() {
    for (source, expected) in [
        ("u8", PrimitiveType::U8),
        ("u16", PrimitiveType::U16),
        ("u32", PrimitiveType::U32),
        ("u64", PrimitiveType::U64),
        ("s8", PrimitiveType::S8),
        ("s16", PrimitiveType::S16),
        ("s32", PrimitiveType::S32),
        ("s64", PrimitiveType::S64),
        ("f32", PrimitiveType::F32),
        ("f64", PrimitiveType::F64),
        ("char", PrimitiveType::Char),
        ("bool", PrimitiveType::Bool),
        ("string", PrimitiveType::String),
    ] {
        assert_eq!(ty(source), Type::Primitive(expected), "{source}");
    }
}

#[test]
fn parses_named_and_handle_types() {
    assert_eq!(ty("my-record"), Type::Named(Ident::new("my-record")));
    assert_eq!(ty("own<blob>"), Type::Own(Ident::new("blob")));
    assert_eq!(ty("borrow<blob>"), Type::Borrow(Ident::new("blob")));
    assert_eq!(ty("%string"), Type::Named(Ident::escaped("string")));
}

#[test]
fn parses_list_types() {
    assert_eq!(
        ty("list<u8>"),
        Type::List {
            element: Box::new(Type::Primitive(PrimitiveType::U8)),
            length: None,
        }
    );
    assert_eq!(
        ty("list<string, 16>"),
        Type::List {
            element: Box::new(Type::Primitive(PrimitiveType::String)),
            length: Some(16),
        }
    );
    assert_eq!(
        ty("list<list<u8>, 4>"),
        Type::List {
            element: Box::new(Type::List {
                element: Box::new(Type::Primitive(PrimitiveType::U8)),
                length: None,
            }),
            length: Some(4),
        }
    );
}

#[test]
fn parses_tuple_types() {
    assert_eq!(
        ty("tuple<u8>"),
        Type::Tuple(vec![Type::Primitive(PrimitiveType::U8)])
    );
    assert_eq!(
        ty("tuple<u8, string>"),
        Type::Tuple(vec![
            Type::Primitive(PrimitiveType::U8),
            Type::Primitive(PrimitiveType::String),
        ])
    );
    assert_eq!(
        ty("tuple<u8, string,>"),
        Type::Tuple(vec![
            Type::Primitive(PrimitiveType::U8),
            Type::Primitive(PrimitiveType::String),
        ])
    );
}

#[test]
fn parses_option_and_nested_compound_types() {
    assert_eq!(
        ty("option<u32>"),
        Type::Option(Box::new(Type::Primitive(PrimitiveType::U32)))
    );
    assert_eq!(
        ty("option<list<tuple<u8, string>>>"),
        Type::Option(Box::new(Type::List {
            element: Box::new(Type::Tuple(vec![
                Type::Primitive(PrimitiveType::U8),
                Type::Primitive(PrimitiveType::String),
            ])),
            length: None,
        }))
    );
}

#[test]
fn parses_every_result_form() {
    assert_eq!(
        ty("result"),
        Type::Result {
            ok: None,
            err: None
        }
    );
    assert_eq!(
        ty("result<string>"),
        Type::Result {
            ok: Some(Box::new(Type::Primitive(PrimitiveType::String))),
            err: None,
        }
    );
    assert_eq!(
        ty("result<_, errno>"),
        Type::Result {
            ok: None,
            err: Some(Box::new(Type::Named(Ident::new("errno")))),
        }
    );
    assert_eq!(
        ty("result<string, errno>"),
        Type::Result {
            ok: Some(Box::new(Type::Primitive(PrimitiveType::String))),
            err: Some(Box::new(Type::Named(Ident::new("errno")))),
        }
    );
}

#[test]
fn parses_map_with_every_key_type() {
    for (source, expected) in [
        ("u8", MapKey::U8),
        ("u16", MapKey::U16),
        ("u32", MapKey::U32),
        ("u64", MapKey::U64),
        ("s8", MapKey::S8),
        ("s16", MapKey::S16),
        ("s32", MapKey::S32),
        ("s64", MapKey::S64),
        ("char", MapKey::Char),
        ("bool", MapKey::Bool),
        ("string", MapKey::String),
    ] {
        assert_eq!(
            ty(&format!("map<{source}, u32>")),
            Type::Map {
                key: expected,
                value: Box::new(Type::Primitive(PrimitiveType::U32)),
            }
        );
    }
}

#[test]
fn parses_future_and_stream_types() {
    assert_eq!(ty("future"), Type::Future(None));
    assert_eq!(
        ty("future<u32>"),
        Type::Future(Some(Box::new(Type::Primitive(PrimitiveType::U32))))
    );
    assert_eq!(ty("stream"), Type::Stream(None));
    assert_eq!(
        ty("stream<string>"),
        Type::Stream(Some(Box::new(Type::Primitive(PrimitiveType::String))))
    );
}

#[test]
fn parses_deeply_nested_type_expressions() {
    let parsed = ty("list<tuple<option<result<own<blob>, string>>, stream<u8>>>");
    assert!(matches!(parsed, Type::List { .. }));
}

#[test]
fn rejects_invalid_type_expressions() {
    for source in [
        "",
        "list",
        "list<",
        "list<u8",
        "list<u8,>",
        "list<u8, nope>",
        "option",
        "option<u8",
        "tuple<>",
        "tuple<u8,,string>",
        "result<>",
        "result<u8,>",
        "map<foo, u8>",
        "map<string,>",
        "borrow<u8>",
        "own<u8>",
        "future<",
        "stream<u8",
        "variant",
    ] {
        assert!(parse_type(source).is_err(), "{source:?} should not parse");
    }
}
