//! Functions, accessors, records, variants, enums, flags, and resources.

use super::*;

/// A named function parameter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct NamedType {
    /// Parameter name.
    pub name: Ident,
    #[parse(punct(Colon))]
    _colon: (),
    /// Parameter type.
    pub ty: Type,
}

/// A parenthesized parameter list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct ParamList {
    #[parse(punct(LParen))]
    _open: (),
    #[parse(separated0(Comma))]
    pub params: Vec<NamedType>,
    #[parse(punct(RParen))]
    _close: (),
}

/// A function return type (`-> T`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct ReturnType {
    #[parse(punct(TokArrow))]
    _arrow: (),
    /// Returned type.
    pub ty: Type,
}

/// The `async` marker before a function type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct AsyncMarker {
    #[parse(punct(Kw<TokAsync>))]
    _keyword: (),
}

/// The callable shape of a function type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub enum FunctionKind {
    /// `func`
    Func(#[parse(punct(Kw<TokFunc>))] ()),
    /// `get`
    Get(#[parse(punct(Kw<TokGet>))] ()),
    /// `set`
    Set(#[parse(punct(Kw<TokSet>))] ()),
}

/// A function type: `'async'? ('func' | 'get' | 'set') (params) ('->' ty)?`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct FunctionType {
    /// Optional `async` marker.
    pub async_: Option<AsyncMarker>,
    /// Whether this is a plain function, getter, or setter.
    pub kind: FunctionKind,
    /// Parameters.
    pub params: ParamList,
    /// Optional return type.
    pub result: Option<ReturnType>,
}

/// A function item in an interface: `name: func-type;`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct Function {
    /// Function name.
    pub name: Ident,
    #[parse(punct(Colon))]
    _colon: (),
    /// Function signature.
    pub ty: FunctionType,
    #[parse(punct(Semi))]
    _semi: (),
}

/// A `type name = ty;` alias.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[parse(ws_all)]
pub struct TypeAliasDecl {
    #[parse(punct(Kw<TokType>))]
    _keyword: (),
    /// Alias name.
    pub name: Ident,
    #[parse(punct(Eq))]
    _eq: (),
    /// Aliased type.
    pub ty: Type,
    #[parse(punct(Semi))]
    _semi: (),
}

