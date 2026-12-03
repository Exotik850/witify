mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Entry points and full documents
// ------------------------------------------------------------------------

#[test]
fn inherent_parse_entry_points_accept_comments() {
    assert_eq!(
        Document::parse("// comment\ninterface i {}")
            .expect("document")
            .items
            .len(),
        1
    );
    assert_eq!(
        Interface::parse("/* comment */ interface i {}")
            .expect("interface")
            .name,
        "i"
    );
    assert_eq!(
        World::parse("// comment\nworld w {}").expect("world").name,
        "w"
    );
    assert_eq!(
        Type::parse("/* comment */ list<u8>").expect("type"),
        Type::List {
            element: Box::new(Type::Primitive(PrimitiveType::U8)),
            length: None,
        }
    );
    assert_eq!(
        Path::parse("// comment\nwasi:http/types")
            .expect("path")
            .to_string(),
        "wasi:http/types"
    );
    assert_eq!(
        Ident::parse("// comment\n%interface").expect("ident").name,
        "interface"
    );
    assert_eq!(
        Version::parse("// comment\n1.2.3")
            .expect("version")
            .to_string(),
        "1.2.3"
    );
    assert_eq!(
        RootPackage::parse("// comment\npackage local:demo;")
            .expect("root package")
            .name
            .to_string(),
        "local:demo"
    );
    assert_eq!(
        NestedPackage::parse("package local:demo { interface i {} }")
            .expect("nested package")
            .items
            .len(),
        1
    );
}

#[test]
fn document_alias_matches_parse_function() {
    let via_function = parse(SAMPLE).expect("document");
    let via_entry = parse_file(SAMPLE).expect("file");
    assert_eq!(via_function, via_entry);
    assert_eq!(via_function, Document::parse(SAMPLE).expect("inherent"));
}

#[test]
fn sample_interface_and_world_contents_are_preserved() {
    let parsed = file(SAMPLE);
    let types = &parsed.interfaces().next().expect("types interface").items;

    assert_eq!(types.len(), 16);
    assert_eq!(item_type(&types[0]).as_alias_name(), Some("size"));

    let world = parsed.worlds().next().expect("world");
    assert_eq!(world.name, "command");
    assert_eq!(world.items.len(), 8);
    assert_eq!(
        world.items[0]
            .kind
            .as_include()
            .map(|include| include.path.to_string()),
        Some("wasi:cli/command".to_string())
    );
    assert!(world.items[5].external_id.is_some());
}

#[test]
fn rejects_trailing_input_after_a_valid_document() {
    assert!(parse_file("interface i {} trailing").is_err());
    assert!(parse_interface("interface i {} trailing").is_err());
    assert!(parse_world("world w {} trailing").is_err());
    assert!(parse_type("u8 trailing").is_err());
}

// Small helpers used only by the sample-wide test above.
trait TypeDefinitionTestExt {
    fn as_alias_name(&self) -> Option<&str>;
}

impl TypeDefinitionTestExt for TypeDefinition {
    fn as_alias_name(&self) -> Option<&str> {
        match self {
            TypeDefinition::TypeAlias(alias) => Some(alias.name.as_str()),
            _ => None,
        }
    }
}

trait WorldItemKindTestExt {
    fn as_include(&self) -> Option<&Include>;
}

impl WorldItemKindTestExt for WorldItemKind {
    fn as_include(&self) -> Option<&Include> {
        match self {
            WorldItemKind::Include(include) => Some(include),
            _ => None,
        }
    }
}
