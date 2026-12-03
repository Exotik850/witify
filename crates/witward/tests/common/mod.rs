#![allow(dead_code)]

use typeward::parse::parse_complete_input;
use witward::*;

// ------------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------------

pub fn parse_ast<T>(source: &str) -> T
where
    for<'a> T: typeward::parse::Parse<'a, WitInput<'a>>,
{
    parse_complete_input(WitInput::new(source))
        .unwrap_or_else(|error| panic!("failed to parse {source:?}: {error}"))
}

pub fn file(source: &str) -> WitFile {
    parse_file(source).unwrap_or_else(|error| panic!("failed to parse file: {error}"))
}

pub fn interface(source: &str) -> Interface {
    parse_interface(source).unwrap_or_else(|error| panic!("failed to parse interface: {error}"))
}

pub fn world(source: &str) -> World {
    parse_world(source).unwrap_or_else(|error| panic!("failed to parse world: {error}"))
}

pub fn ty(source: &str) -> Type {
    parse_type(source).unwrap_or_else(|error| panic!("failed to parse type {source:?}: {error}"))
}

pub fn item_function(item: &InterfaceItem) -> &Function {
    match &item.kind {
        InterfaceItemKind::Function(function) => function,
        other => panic!("expected function item, got {other:?}"),
    }
}

pub fn item_type(item: &InterfaceItem) -> &TypeDefinition {
    match &item.kind {
        InterfaceItemKind::Type(ty) => ty,
        other => panic!("expected type item, got {other:?}"),
    }
}

pub fn item_resource(item: &InterfaceItem) -> &ResourceDecl {
    match item_type(item) {
        TypeDefinition::Resource(resource) => resource,
        other => panic!("expected resource, got {other:?}"),
    }
}

pub fn item_use(item: &InterfaceItem) -> &UseItem {
    match &item.kind {
        InterfaceItemKind::Use(use_item) => use_item,
        other => panic!("expected use item, got {other:?}"),
    }
}

pub fn import_export(item: &WorldItem) -> &ImportExport {
    match &item.kind {
        WorldItemKind::ImportExport(import_export) => import_export,
        other => panic!("expected import/export, got {other:?}"),
    }
}

pub fn named_import(import: &ImportExport) -> &NamedImportExport {
    match &import.item {
        ImportExportItem::Named(named) => named,
        other => panic!("expected named import/export, got {other:?}"),
    }
}

pub const SAMPLE: &str = r#"
    // A package with a nested package and a wide selection of syntax.
    package local:demo@1.2.3;

    use wasi:http/types@1.0.0 as http-types;

    /// Types are hoisted into the package namespace.
    interface types {
        type size = u32;
        type maybe-size = option<u32>;
        type fixed = list<u8, 4>;
        type pair = tuple<u32, string>;
        type fallible = result<string, errno>;
        type empty-result = result;
        type mapping = map<string, list<u8>>;
        type pending = future<u32>;
        type events = stream<string>;

        enum errno {
            too-big,
            too-small,
        }

        flags permissions {
            read,
            write,
            exec,
        }

        record pair-record {
            x: u32,
            y: u32,
        }

        variant filter {
            all,
            none,
            some(list<string>),
        }

        resource blob {
            constructor(init: list<u8>);
            read: func(n: u32) -> list<u8>;
            write: func(bytes: list<u8>);
            merge: static func(lhs: borrow<blob>, rhs: borrow<blob>) -> blob;
            position: get() -> u64;
            position: set(value: u64);
        }

        use http-types.{request as req, response};

        transform: func(
            value: req,
            metadata: list<pair-record>,
        ) -> result<response, errno>;
    }

    @since(version = 1.0.0)
    interface host {
        @since(version = 1.0.0)
        log: func(msg: string);
    }

    world command {
        include wasi:cli/command with { run as execute };

        import wasi:filesystem/types;
        import host;
        import console: interface {
            log: func(message: string);
        }
        import custom: host;

        @external-id("https://esm.unpkg.com/slugify@1.6.6")
        import slugify: func(text: string) -> string;

        export run: func(args: list<string>);
        export host;
    }

    package local:other {
        interface utility {
            ping: func();
        }
    }
"#;
