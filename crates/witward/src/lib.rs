#![doc = include_str!("../README.md")]
#![recursion_limit = "512"]

//! The crate exposes a [`typeward`]-based AST for the WIT text format.
//!
//! The main entry points are [`parse_file`], [`parse_interface`], [`parse_world`],
//! and [`parse_type`].  Parsing accepts the complete WIT trivia rules,
//! including nested block comments.

use typeward::{error::ParseResult, parse::parse_complete_input};

pub mod ast;
pub mod input;
pub mod tokens;

pub use ast::*;
pub use input::WitInput;

/// Parses a complete WIT file.
pub fn parse_file(source: &str) -> ParseResult<WitFile> {
    parse_complete_input(WitInput::new(source))
}

/// Alias for [`parse_file`].
pub fn parse(source: &str) -> ParseResult<Document> {
    parse_file(source)
}

/// Parses a single `interface ... { ... }` definition, including feature gates.
pub fn parse_interface(source: &str) -> ParseResult<Interface> {
    parse_complete_input(WitInput::new(source))
}

/// Parses a single `world ... { ... }` definition, including feature gates.
pub fn parse_world(source: &str) -> ParseResult<World> {
    parse_complete_input(WitInput::new(source))
}

/// Parses a single WIT type expression.
pub fn parse_type(source: &str) -> ParseResult<Type> {
    parse_complete_input(WitInput::new(source))
}

/// Parses a package name such as `wasi:clocks@0.2.0`.
pub fn parse_package_name(source: &str) -> ParseResult<PackageName> {
    parse_complete_input(WitInput::new(source))
}

impl WitFile {
    /// Parses a complete WIT file, including comments.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_file(source)
    }
}

impl Interface {
    /// Parses a complete interface, including comments.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_interface(source)
    }
}

impl World {
    /// Parses a complete world, including comments.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_world(source)
    }
}

impl Type {
    /// Parses a complete type expression, including comments.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_type(source)
    }
}

impl Ident {
    /// Parses a complete identifier, including comments.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_complete_input(WitInput::new(source))
    }
}

impl Version {
    /// Parses a complete semantic version.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_complete_input(WitInput::new(source))
    }
}

impl RootPackage {
    /// Parses a complete `package name;` declaration.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_complete_input(WitInput::new(source))
    }
}

impl NestedPackage {
    /// Parses a complete nested `package name { ... }` definition.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_complete_input(WitInput::new(source))
    }
}

impl Path {
    /// Parses a complete package/interface path.
    pub fn parse(source: &str) -> ParseResult<Self> {
        parse_complete_input(WitInput::new(source))
    }
}
