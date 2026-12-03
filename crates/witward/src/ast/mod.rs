//! Abstract syntax tree for the WIT text format.
//!
//! The AST is split into focused modules so grammar areas can evolve without
//! making one large file unreadable.  All types are re-exported from
//! [`crate::ast`], and every type implements [`typeward::parse::Parse`].
//!
//! The public data model is intentionally lossless where the WIT text format
//! has meaningful syntax (for example whether an identifier was escaped with
//! `%`, or whether a list carries a fixed length), while punctuation is
//! represented by private parser markers.
//!
//! With the `serde` feature enabled, every AST type implements
//! `serde::Serialize` and `serde::Deserialize`.  Parser markers are skipped in
//! that representation, so serializing an AST yields only the data that was
//! parsed rather than the punctuation that happened to be consumed.

#![allow(clippy::manual_non_exhaustive)]

use typeward::combinators::KeywordBoundary;
use typeward::prelude::*;

use crate::tokens::*;

/// WIT keywords must be followed by a real token boundary.
///
/// Unlike `typeward`'s default identifier boundary, `-` is part of a WIT
/// kebab-case identifier, so `list-foo` is an identifier rather than the
/// `list` keyword followed by `-foo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WitKeywordBoundary;

impl KeywordBoundary for WitKeywordBoundary {
    fn is_boundary(ch: char) -> bool {
        !(ch.is_alphanumeric() || ch == '_' || ch == '-')
    }
}

/// A WIT-aware keyword parser.
pub type Kw<T> = typeward::combinators::Keyword<T, WitKeywordBoundary>;

mod file;
mod function;
mod gate;
mod ident;
mod path;
mod ty;
mod world;

pub use file::*;
pub use function::*;
pub use gate::*;
pub use ident::*;
pub use path::*;
pub use ty::*;
pub use world::*;
