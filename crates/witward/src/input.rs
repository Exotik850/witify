//! Input wrapper that understands WIT trivia (whitespace and comments).
//!
//! [`WitInput`] behaves like `&str` for every parser in `typeward`, but its
//! [`Input::trim_start`] implementation also skips WIT line comments (`//...`)
//! and (nestable) block comments (`/* ... */`).  This means the ordinary
//! `typeward::combinators::Ws` combinator skips comments as well, without
//! requiring every grammar rule to mention comments explicitly.

use std::borrow::Cow;

use stable_pattern::Pattern;
use typeward::{
    error::{ParseError, ParseResult},
    input::Input,
    parse::{ParseOffsetAnchor, ParseOffsetInput},
};

/// A lightweight, copyable view over WIT source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WitInput<'a> {
    raw: &'a str,
}

impl<'a> WitInput<'a> {
    /// Creates a WIT input view over `raw`.
    #[must_use]
    pub const fn new(raw: &'a str) -> Self {
        Self { raw }
    }

    /// Returns the underlying source text.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.raw
    }
}

impl<'a> From<&'a str> for WitInput<'a> {
    fn from(value: &'a str) -> Self {
        Self::new(value)
    }
}

/// Skips whitespace, line comments, and nested block comments.
fn skip_trivia(mut input: &str) -> &str {
    loop {
        input = input.trim_start();

        if input.starts_with("//") {
            input = match input.find('\n') {
                Some(index) => &input[index + 1..],
                None => "",
            };
            continue;
        }

        if input.starts_with("/*") {
            let mut depth = 1_usize;
            let mut index = 2_usize;

            while index < input.len() && depth > 0 {
                let rest = &input[index..];

                if rest.starts_with("/*") {
                    depth += 1;
                    index += 2;
                } else if rest.starts_with("*/") {
                    depth -= 1;
                    index += 2;
                } else {
                    let ch = rest.chars().next().expect("index is a char boundary");
                    index += ch.len_utf8();
                }
            }

            // Treat an unterminated block comment as an error by leaving it in
            // the input.  Parsers will fail to match any token there and the
            // final `parse_complete` check reports it as trailing input.
            if depth != 0 {
                return input;
            }

            input = &input[index..];
            continue;
        }

        return input;
    }
}

fn byte_offset_from(start: usize, len: usize, root: ParseOffsetAnchor) -> Option<usize> {
    let current_end = start.saturating_add(len);
    let root_end = root.start().saturating_add(root.len());

    if start < root.start() || current_end > root_end {
        return None;
    }

    Some(start.saturating_sub(root.start()))
}

impl<'a> Input<'a> for WitInput<'a> {
    fn input_len(self) -> usize {
        self.raw.len()
    }

    fn trim_start(self) -> Self {
        Self::new(skip_trivia(self.raw))
    }

    fn is_empty(self) -> bool {
        self.raw.is_empty()
    }

    fn display(self) -> Cow<'a, str> {
        self.raw.into()
    }

    fn strip_prefix(self, prefix: &str) -> ParseResult<Option<Self>> {
        Ok(self.raw.strip_prefix(prefix).map(Self::new))
    }

    fn advance(self, bytes: usize) -> ParseResult<Self> {
        if bytes > self.raw.len() {
            return Err(ParseError::fatal(
                "invalid input bounds while advancing WIT input",
            ));
        }
        if !self.raw.is_char_boundary(bytes) {
            return Err(ParseError::fatal(
                "invalid UTF-8 boundary while advancing WIT input",
            ));
        }

        Ok(Self::new(&self.raw[bytes..]))
    }

    fn find(self, needle: &str) -> ParseResult<Option<Self>> {
        Ok(self
            .raw
            .find(needle)
            .map(|index| Self::new(&self.raw[index..])))
    }

    fn slice_to(self, end: Self) -> ParseResult<Self> {
        if end.raw.len() > self.raw.len() {
            return Err(ParseError::fatal(
                "invalid input bounds while slicing WIT input",
            ));
        }

        let consumed = self.raw.len() - end.raw.len();
        Ok(Self::new(&self.raw[..consumed]))
    }

    fn take_char(self) -> ParseResult<Option<(char, Self)>> {
        let mut chars = self.raw.chars();
        Ok(chars.next().map(|ch| (ch, Self::new(chars.as_str()))))
    }

    fn take_while<P>(self, predicate: P) -> ParseResult<(Cow<'a, str>, Self)>
    where
        P: for<'b> Pattern<'b> + Copy,
    {
        let (matched, rest) = <&'a str as Input<'a>>::take_while(self.raw, predicate)?;
        Ok((matched, Self::new(rest)))
    }

    fn take_till<P>(self, predicate: P) -> ParseResult<(Cow<'a, str>, Self)>
    where
        P: for<'b> Pattern<'b> + Copy,
    {
        let (matched, rest) = <&'a str as Input<'a>>::take_till(self.raw, predicate)?;
        Ok((matched, Self::new(rest)))
    }
}

impl<'a> ParseOffsetInput<'a> for WitInput<'a> {
    fn parse_offset_anchor(self) -> ParseOffsetAnchor {
        ParseOffsetAnchor::new(self.raw.as_ptr() as usize, self.raw.len())
    }

    fn parse_offset_from(self, root: ParseOffsetAnchor) -> Option<usize> {
        byte_offset_from(self.raw.as_ptr() as usize, self.raw.len(), root)
    }
}

impl<'a> std::ops::Deref for WitInput<'a> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.raw
    }
}
