mod common;

use common::*;
use witward::*;

// ------------------------------------------------------------------------
// String literals
// ------------------------------------------------------------------------

#[test]
fn parses_string_literal_escapes() {
    let literal: StringLiteral = parse_ast(r#""a\tb\n\r\0\"\\\u{1f600}\7f""#);
    assert_eq!(literal.value, "a\tb\n\r\0\"\\😀\u{7f}");
}

#[test]
fn parses_empty_and_unicode_string_literals() {
    assert_eq!(parse_ast::<StringLiteral>(r#""""#).value, "");
    assert_eq!(
        parse_ast::<StringLiteral>(r#""snowman ☃""#).value,
        "snowman ☃"
    );
    assert_eq!(
        parse_ast::<StringLiteral>(r#""\u{7fff}""#).value,
        "\u{7fff}"
    );
}

#[test]
fn rejects_invalid_string_literals() {
    for source in [
        r#""unterminated"#,
        r#""bad\q""#,
        r#""\u{}""#,
        r#""\u{zz}""#,
        r#""\u{110000}""#,
        r#""\7""#,
    ] {
        assert!(
            typeward::parse::parse_complete_input::<_, StringLiteral>(WitInput::new(source))
                .is_err(),
            "{source:?} should not parse"
        );
    }
}
