//! Files, root package declarations, and nested packages.

use super::*;

/// A top-level `use` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct TopLevelUse {
    #[parse(punct(Kw<TokUse>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// The imported interface.
    pub path: UsePath,
    /// Optional local rename.
    pub rename: Option<TopLevelRename>,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// The `as name` part of a top-level `use`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct TopLevelRename {
    #[parse(punct(Kw<TokAs>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _as: (),
    /// Local name.
    pub name: Ident,
}

/// A top-level item in a WIT file or nested package.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum WitItem {
    /// `package name { ... }`
    Package(NestedPackage),
    /// A top-level `use`.
    Use(TopLevelUse),
    /// An `interface`.
    Interface(Interface),
    /// A `world`.
    World(World),
}

/// A nested package definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct NestedPackage {
    #[parse(punct(Kw<TokPackage>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Package name.
    pub name: PackageName,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    pub items: Vec<WitItem>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// The root `package name;` declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct RootPackage {
    #[parse(punct(Kw<TokPackage>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Package name.
    pub name: PackageName,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// A complete WIT file.
///
/// The root `package ...;` declaration is optional because files other than the
/// root file of a package may omit it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct WitFile {
    /// Optional root package declaration.
    pub package: Option<RootPackage>,
    /// Interfaces, worlds, top-level uses, and nested packages.
    pub items: Vec<WitItem>,
}

/// Backwards-compatible name for a complete WIT file document.
pub type Document = WitFile;
/// Backwards-compatible name for the root `package ...;` declaration.
pub type WitPackage = RootPackage;

impl WitFile {
    /// Iterates over all interfaces defined directly in this file.
    pub fn interfaces(&self) -> impl Iterator<Item = &Interface> {
        self.items.iter().filter_map(|item| match item {
            WitItem::Interface(interface) => Some(interface),
            _ => None,
        })
    }

    /// Iterates over all worlds defined directly in this file.
    pub fn worlds(&self) -> impl Iterator<Item = &World> {
        self.items.iter().filter_map(|item| match item {
            WitItem::World(world) => Some(world),
            _ => None,
        })
    }
}
