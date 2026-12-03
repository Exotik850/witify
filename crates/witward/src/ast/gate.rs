//! Feature gates and `@external-id` annotations.

use super::*;

/// The `@unstable(feature = name)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct UnstableGate {
    #[parse(punct(At))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _at: (),
    #[parse(punct(Kw<TokUnstable>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(punct(Kw<TokFeature>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _feature: (),
    #[parse(punct(Eq))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _eq: (),
    /// The feature name.
    pub feature: Ident,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// The `@since(version = x.y.z)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct SinceGate {
    #[parse(punct(At))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _at: (),
    #[parse(punct(Kw<TokSince>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(punct(Kw<TokVersion>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _version: (),
    #[parse(punct(Eq))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _eq: (),
    /// The version in which the item was introduced.
    pub version: Version,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// The `@deprecated(version = x.y.z)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct DeprecatedGate {
    #[parse(punct(At))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _at: (),
    #[parse(punct(Kw<TokDeprecated>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(punct(Kw<TokVersion>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _version: (),
    #[parse(punct(Eq))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _eq: (),
    /// The version in which the item was deprecated.
    pub version: Version,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// One feature-gate annotation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum FeatureGate {
    /// `@unstable(feature = ...)`
    Unstable(UnstableGate),
    /// `@since(version = ...)`
    Since(SinceGate),
    /// `@deprecated(version = ...)`
    Deprecated(DeprecatedGate),
}

/// The `@external-id("...")` annotation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ExternalIdAttribute {
    #[parse(punct(At))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _at: (),
    #[parse(punct(TokExternalId))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    /// The external name.
    pub value: StringLiteral,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}
