mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Type definitions
// ------------------------------------------------------------------------

#[test]
fn parses_records_variants_enums_flags_and_aliases() {
    let parsed = interface(
        r#"
        interface i {
            record empty {}
            record rec {
                a: u8,
                b: string,
            }
            variant v {
                none,
                some(u8),
            }
            enum e {
                a,
                b,
            }
            flags fl {
                read,
                write,
            }
            type alias = u64;
        }
        "#,
    );

    assert_eq!(parsed.items.len(), 6);

    match item_type(&parsed.items[0]) {
        TypeDefinition::Record(record) => {
            assert_eq!(record.name, "empty");
            assert!(record.fields.is_empty());
        }
        other => panic!("expected record, got {other:?}"),
    }

    match item_type(&parsed.items[1]) {
        TypeDefinition::Record(record) => {
            assert_eq!(record.name, "rec");
            assert_eq!(record.fields.len(), 2);
            assert_eq!(record.fields[0].name, "a");
            assert_eq!(record.fields[1].ty, Type::Primitive(PrimitiveType::String));
        }
        other => panic!("expected record, got {other:?}"),
    }

    match item_type(&parsed.items[2]) {
        TypeDefinition::Variant(variant) => {
            assert_eq!(variant.name, "v");
            assert_eq!(variant.cases.len(), 2);
            assert!(variant.cases[0].payload.is_none());
            let payload = variant.cases[1].payload.as_ref().expect("payload");
            assert_eq!(payload.ty, Type::Primitive(PrimitiveType::U8));
        }
        other => panic!("expected variant, got {other:?}"),
    }

    match item_type(&parsed.items[3]) {
        TypeDefinition::Enum(enumeration) => {
            assert_eq!(enumeration.cases.len(), 2);
            assert_eq!(enumeration.cases[1], "b");
        }
        other => panic!("expected enum, got {other:?}"),
    }

    match item_type(&parsed.items[4]) {
        TypeDefinition::Flags(flags) => {
            assert_eq!(flags.flags.len(), 2);
            assert_eq!(flags.flags[0], "read");
        }
        other => panic!("expected flags, got {other:?}"),
    }

    match item_type(&parsed.items[5]) {
        TypeDefinition::TypeAlias(alias) => {
            assert_eq!(alias.name, "alias");
            assert_eq!(alias.ty, Type::Primitive(PrimitiveType::U64));
        }
        other => panic!("expected alias, got {other:?}"),
    }
}

#[test]
fn parses_bare_and_empty_resources() {
    let parsed = interface("interface i { resource bare; resource empty {} }");
    assert!(matches!(
        item_resource(&parsed.items[0]).body,
        ResourceBody::Empty(_)
    ));
    match &item_resource(&parsed.items[1]).body {
        ResourceBody::Methods(methods) => assert!(methods.methods.is_empty()),
        other => panic!("expected methods, got {other:?}"),
    }
}

#[test]
fn parses_resource_constructors_methods_and_accessors() {
    let parsed = interface(
        r#"
        interface i {
            resource r {
                constructor(init: list<u8>);
                constructor() -> result<r>;
                read: func(n: u32) -> list<u8>;
                write: func(bytes: list<u8>);
                merge: static func(lhs: borrow<r>, rhs: borrow<r>) -> r;
                position: get() -> u64;
                position: set(value: u64);
                size: static get() -> u64;
                max: static set(value: u64);
            }
        }
        "#,
    );

    let resource = item_resource(&parsed.items[0]);
    let ResourceBody::Methods(methods) = &resource.body else {
        panic!("expected methods");
    };
    assert_eq!(methods.methods.len(), 9);

    match &methods.methods[0].kind {
        ResourceMethodKind::Constructor(constructor) => {
            assert_eq!(constructor.params.params.len(), 1);
            assert!(constructor.result.is_none());
        }
        other => panic!("expected constructor, got {other:?}"),
    }

    match &methods.methods[1].kind {
        ResourceMethodKind::Constructor(constructor) => {
            let result = constructor.result.as_ref().expect("fallible constructor");
            assert!(matches!(result.ty, Type::Result { .. }));
        }
        other => panic!("expected constructor, got {other:?}"),
    }

    let read = match &methods.methods[2].kind {
        ResourceMethodKind::Function(function) => function,
        other => panic!("expected function, got {other:?}"),
    };
    assert_eq!(read.name, "read");
    assert!(!read.is_static);
    assert!(matches!(read.ty.kind, FunctionKind::Func(_)));

    let merge = match &methods.methods[4].kind {
        ResourceMethodKind::Function(function) => function,
        other => panic!("expected function, got {other:?}"),
    };
    assert!(merge.is_static);
    assert_eq!(merge.ty.params.params[0].ty, Type::Borrow(Ident::new("r")));

    let getter = match &methods.methods[5].kind {
        ResourceMethodKind::Function(function) => function,
        other => panic!("expected getter, got {other:?}"),
    };
    assert!(matches!(getter.ty.kind, FunctionKind::Get(_)));

    let static_getter = match &methods.methods[7].kind {
        ResourceMethodKind::Function(function) => function,
        other => panic!("expected static getter, got {other:?}"),
    };
    assert!(static_getter.is_static);
    assert!(matches!(static_getter.ty.kind, FunctionKind::Get(_)));

    let static_setter = match &methods.methods[8].kind {
        ResourceMethodKind::Function(function) => function,
        other => panic!("expected static setter, got {other:?}"),
    };
    assert!(static_setter.is_static);
    assert!(matches!(static_setter.ty.kind, FunctionKind::Set(_)));
}

#[test]
fn parses_resource_method_gates_and_external_ids() {
    let parsed = interface(
        r#"
        interface i {
            resource r {
                @since(version = 1.0.0)
                @external-id("ctor")
                constructor();
                @deprecated(version = 2.0.0)
                @external-id("method")
                m: func();
            }
        }
        "#,
    );

    let ResourceBody::Methods(methods) = &item_resource(&parsed.items[0]).body else {
        panic!("expected methods");
    };

    assert_eq!(methods.methods[0].gates.len(), 1);
    assert_eq!(
        methods.methods[0].external_id.as_ref().unwrap().value.value,
        "ctor"
    );
    assert_eq!(methods.methods[1].gates.len(), 1);
    assert_eq!(
        methods.methods[1].external_id.as_ref().unwrap().value.value,
        "method"
    );
}
