//! Identifiers, escaped names, string literals, and reserved words.

use super::*;

/// A WIT identifier.
///
/// WIT identifiers are kebab-case labels.  The `%` prefix may be used to write
/// a label that would otherwise be a reserved keyword.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

