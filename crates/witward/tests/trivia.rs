mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// Trivia / comments
// ------------------------------------------------------------------------

#[test]
fn comments_are_ignored_between_tokens_and_at_end_of_input() {
    let parsed = file(
        r#"
        /* leading /* nested /* deeply */ */ */
        package /* before name */ local /* colon */ : /* after colon */ demo /* semicolon */ ;
        interface /* name follows */ thing {
            type /* alias name */ t /* equals */ = /* type */ u32;
        } // trailing line comment
        "#,
    );

    assert_eq!(
        parsed.package.as_ref().unwrap().name.to_string(),
        "local:demo"
    );
    assert_eq!(parsed.interfaces().next().unwrap().name, "thing");
}

#[test]
fn comments_are_allowed_inside_paths_and_types() {
    let path = Path::parse("wasi /* one */ : /* two */ clocks / monotonic-clock").expect("path");
    assert_eq!(path.to_string(), "wasi:clocks/monotonic-clock");

    assert_eq!(
        ty("list</* element */ u8 /* length */, /* value */ 4>"),
        Type::List {
            element: Box::new(Type::Primitive(PrimitiveType::U8)),
            length: Some(4),
        }
    );
}

#[test]
fn comments_markers_inside_string_literals_are_text() {
    let literal: StringLiteral = parse_ast(r#""// not a comment /* still text */""#);
    assert_eq!(literal.value, "// not a comment /* still text */");
}

#[test]
fn unterminated_block_comment_does_not_panic() {
    // The trivia skipper treats an unterminated block comment as consuming
    // the rest of the input.  Parsing syntax after it therefore fails, but
    // the parser remains well-behaved.
    assert!(parse_file("interface i {} /* unterminated").is_err());
    assert!(parse_interface("/* unterminated").is_err());
}
