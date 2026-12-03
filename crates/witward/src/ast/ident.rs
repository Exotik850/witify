//! Identifiers, escaped names, string literals, and reserved words.

use super::*;

/// A WIT identifier.
///
/// WIT identifiers are kebab-case labels.  The `%` prefix may be used to write
/// a label that would otherwise be a reserved keyword.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ident {
    /// The identifier text without the optional `%` escape marker.
    pub name: String,
    /// Whether the source spelling used the `%` escape marker.
    pub escaped: bool,
}

impl Ident {
    /// Creates an unescaped identifier.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            escaped: false,
        }
    }

    /// Creates an escaped (`%`-prefixed) identifier.
    #[must_use]
    pub fn escaped(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            escaped: true,
        }
    }

    /// Returns the identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::ops::Deref for Ident {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.name
    }
}

impl AsRef<str> for Ident {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.escaped {
            write!(f, "%{}", self.name)
        } else {
            f.write_str(&self.name)
        }
    }
}

impl PartialEq<str> for Ident {
    fn eq(&self, other: &str) -> bool {
        self.name == other
    }
}

impl PartialEq<&str> for Ident {
    fn eq(&self, other: &&str) -> bool {
        self.name == *other
    }
}

/// The reserved words from the WIT lexical grammar.
#[must_use]
pub fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "bool"
            | "borrow"
            | "char"
            | "constructor"
            | "enum"
            | "export"
            | "f32"
            | "f64"
            | "flags"
            | "from"
            | "func"
            | "future"
            | "import"
            | "include"
            | "interface"
            | "list"
            | "map"
            | "option"
            | "own"
            | "package"
            | "record"
            | "resource"
            | "result"
            | "s16"
            | "s32"
            | "s64"
            | "s8"
            | "static"
            | "stream"
            | "string"
            | "tuple"
            | "type"
            | "u16"
            | "u32"
            | "u64"
            | "u8"
            | "use"
            | "variant"
            | "with"
            | "world"
    )
}

fn consume_word<'a, I>(input: I) -> ParseResult<Option<(String, I)>>
where
    I: ParseOffsetInput<'a>,
{
    let Some((first, mut rest)) = input.take_char()? else {
        return Ok(None);
    };

    if !first.is_ascii_alphabetic() {
        return Ok(None);
    }

    let uppercase = first.is_ascii_uppercase();
    let mut word = String::new();
    word.push(first);

    while let Some((ch, next)) = rest.take_char()? {
        if ch.is_ascii_digit() || (ch.is_ascii_alphabetic() && ch.is_ascii_uppercase() == uppercase)
        {
            word.push(ch);
            rest = next;
        } else {
            break;
        }
    }

    Ok(Some((word, rest)))
}

impl<'a, I> Parse<'a, I> for Ident
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, _context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let mut cursor = input.trim_start();

        let (escaped, after_escape) = match cursor.strip_prefix("%")? {
            Some(rest) => (true, rest),
            None => (false, cursor),
        };
        cursor = after_escape;

        let Some((first_word, mut rest)) = consume_word(cursor)? else {
            return Err(ParseError::custom(
                "expected a WIT identifier (a kebab-case label)",
            ));
        };

        let mut name = String::new();
        name.push_str(&first_word);

        while let Some(after_dash) = rest.strip_prefix("-")? {
            let Some((word, next)) = consume_word(after_dash)? else {
                return Err(ParseError::custom(
                    "expected an identifier segment after `-`",
                ));
            };

            name.push('-');
            name.push_str(&word);
            rest = next;
        }

        if !escaped && is_keyword(&name) {
            return Err(ParseError::custom(format!(
                "keyword `{name}` must be written as `%{name}` when used as an identifier"
            )));
        }

        Ok((Self { name, escaped }, rest))
    }
}

/// A WIT string literal, decoded to its textual value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct StringLiteral {
    /// The decoded string value.
    pub value: String,
}

impl<'a, I> Parse<'a, I> for StringLiteral
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, _context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let cursor = input.trim_start();
        let Some(mut cursor) = cursor.strip_prefix("\"")? else {
            return Err(ParseError::custom("expected a string literal"));
        };

        let mut value = String::new();

        loop {
            let Some((ch, rest)) = cursor.take_char()? else {
                return Err(ParseError::custom("unterminated string literal"));
            };
            cursor = rest;

            match ch {
                '"' => return Ok((Self { value }, cursor)),
                '\\' => {
                    let Some((escape, rest)) = cursor.take_char()? else {
                        return Err(ParseError::custom(
                            "unterminated escape sequence in string literal",
                        ));
                    };
                    cursor = rest;

                    match escape {
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),
                        'n' => value.push('\n'),
                        'r' => value.push('\r'),
                        't' => value.push('\t'),
                        '0' => value.push('\0'),
                        'u' => {
                            let Some(after_open) = cursor.strip_prefix("{")? else {
                                return Err(ParseError::custom(
                                    "expected `{` after `\\u` in string literal",
                                ));
                            };
                            let (digits, after_digits) =
                                after_open.take_while(|c: char| c.is_ascii_hexdigit())?;
                            let Some(after_close) = after_digits.strip_prefix("}")? else {
                                return Err(ParseError::custom(
                                    "expected `}` after unicode escape in string literal",
                                ));
                            };
                            let code = u32::from_str_radix(digits.as_ref(), 16).map_err(|_| {
                                ParseError::custom("invalid unicode escape in string literal")
                            })?;
                            let Some(decoded) = char::from_u32(code) else {
                                return Err(ParseError::custom(
                                    "invalid unicode scalar value in string literal",
                                ));
                            };
                            value.push(decoded);
                            cursor = after_close;
                        }
                        first => {
                            if let Some(second) = first.to_digit(16) {
                                let Some((last, after_last)) = cursor.take_char()? else {
                                    return Err(ParseError::custom(
                                        "expected two hex digits in string escape",
                                    ));
                                };
                                let Some(last) = last.to_digit(16) else {
                                    return Err(ParseError::custom(
                                        "expected two hex digits in string escape",
                                    ));
                                };
                                let byte = (second * 16 + last) as u8;
                                value.push(char::from(byte));
                                cursor = after_last;
                            } else {
                                return Err(ParseError::custom(format!(
                                    "unsupported escape sequence `\\{first}` in string literal"
                                )));
                            }
                        }
                    }
                }
                other => value.push(other),
            }
        }
    }
}
