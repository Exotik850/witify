//! Feature gates and `@external-id` annotations.

use super::*;

/// The `@unstable(feature = name)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct UnstableGate {
    #[parse(punct(At))]
    _at: (),
    #[parse(punct(Kw<TokUnstable>))]
    _keyword: (),
    #[parse(punct(LParen))]
    _open: (),
    #[parse(punct(Kw<TokFeature>))]
    _feature: (),
    #[parse(punct(Eq))]
    _eq: (),
    /// The feature name.
    pub feature: Ident,
    #[parse(punct(RParen))]
    _close: (),
}

/// The `@since(version = x.y.z)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct SinceGate {
    #[parse(punct(At))]
    _at: (),
    #[parse(punct(Kw<TokSince>))]
    _keyword: (),
    #[parse(punct(LParen))]
    _open: (),
    #[parse(punct(Kw<TokVersion>))]
    _version: (),
    #[parse(punct(Eq))]
    _eq: (),
    /// The version in which the item was introduced.
    pub version: Version,
    #[parse(punct(RParen))]
    _close: (),
}

/// The `@deprecated(version = x.y.z)` gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct DeprecatedGate {
    #[parse(punct(At))]
    _at: (),
    #[parse(punct(Kw<TokDeprecated>))]
    _keyword: (),
    #[parse(punct(LParen))]
    _open: (),
    #[parse(punct(Kw<TokVersion>))]
    _version: (),
    #[parse(punct(Eq))]
    _eq: (),
    /// The version in which the item was deprecated.
    pub version: Version,
    #[parse(punct(RParen))]
    _close: (),
}

/// One feature-gate annotation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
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
#[parse(ws_all)]
pub struct ExternalIdAttribute {
    #[parse(punct(At))]
    _at: (),
    #[parse(punct(TokExternalId))]
    _keyword: (),
    #[parse(punct(LParen))]
    _open: (),
    /// The external name.
    pub value: StringLiteral,
    #[parse(punct(RParen))]
    _close: (),
}
