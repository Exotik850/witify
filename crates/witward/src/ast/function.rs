//! Functions, accessors, records, variants, enums, flags, and resources.

use super::*;

/// A named function parameter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct NamedType {
    /// Parameter name.
    pub name: Ident,
    #[parse(punct(Colon))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _colon: (),
    /// Parameter type.
    pub ty: Type,
}

/// A parenthesized parameter list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ParamList {
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub params: Vec<NamedType>,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// A function return type (`-> T`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ReturnType {
    #[parse(punct(TokArrow))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _arrow: (),
    /// Returned type.
    pub ty: Type,
}

/// The `async` marker before a function type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct AsyncMarker {
    #[parse(punct(Kw<TokAsync>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
}

/// The callable shape of a function type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum FunctionKind {
    /// `func`
    Func(
        #[parse(punct(Kw<TokFunc>))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
    /// `get`
    Get(
        #[parse(punct(Kw<TokGet>))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
    /// `set`
    Set(
        #[parse(punct(Kw<TokSet>))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
}

/// A function type: `'async'? ('func' | 'get' | 'set') (params) ('->' ty)?`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct Function {
    /// Function name.
    pub name: Ident,
    #[parse(punct(Colon))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _colon: (),
    /// Function signature.
    pub ty: FunctionType,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// A `type name = ty;` alias.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct TypeAliasDecl {
    #[parse(punct(Kw<TokType>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Alias name.
    pub name: Ident,
    #[parse(punct(Eq))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _eq: (),
    /// Aliased type.
    pub ty: Type,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// A field in a `record`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct RecordField {
    /// Field name.
    pub name: Ident,
    #[parse(punct(Colon))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _colon: (),
    /// Field type.
    pub ty: Type,
}

/// A `record` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct RecordDecl {
    #[parse(punct(Kw<TokRecord>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Record name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub fields: Vec<RecordField>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// The optional payload of a `variant` case.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct VariantPayload {
    #[parse(punct(LParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    /// Payload type.
    pub ty: Type,
    #[parse(punct(RParen))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// A single case in a `variant`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct VariantCase {
    /// Case name.
    pub name: Ident,
    /// Optional payload.
    pub payload: Option<VariantPayload>,
}

/// A `variant` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct VariantDecl {
    #[parse(punct(Kw<TokVariant>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Variant name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub cases: Vec<VariantCase>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// A `flags` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct FlagsDecl {
    #[parse(punct(Kw<TokFlags>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Flags name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub flags: Vec<Ident>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// An `enum` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct EnumDecl {
    #[parse(punct(Kw<TokEnum>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Enum name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub cases: Vec<Ident>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// The body of a resource: either `;` or a braced method list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum ResourceBody {
    /// `resource name { ... }`
    Methods(ResourceMethods),
    /// `resource name;`
    Empty(
        #[parse(punct(Semi))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
}

/// The braced body of a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ResourceMethods {
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    pub methods: Vec<ResourceMethod>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// A `constructor` declaration inside a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct Constructor {
    #[parse(punct(Kw<TokConstructor>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Constructor parameters.
    pub params: ParamList,
    /// Optional fallible-constructor result type.
    pub result: Option<ReturnType>,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// A function declared inside a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ResourceFunction {
    /// Function name.
    pub name: Ident,
    #[parse(punct(Colon))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _colon: (),
    #[parse(flag(StaticMarker))]
    pub is_static: bool,
    /// Function signature.
    pub ty: FunctionType,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// The `static` marker on a resource function.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct StaticMarker {
    #[parse(punct(Kw<TokStatic>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
}

/// The callable part of a resource method.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum ResourceMethodKind {
    /// A resource constructor.
    Constructor(Constructor),
    /// A method or static function.
    Function(ResourceFunction),
}

/// A method, static function, or constructor inside a resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ResourceMethod {
    /// Feature gates attached to this method.
    pub gates: Vec<FeatureGate>,
    /// Optional external id.
    pub external_id: Option<ExternalIdAttribute>,
    /// The method itself.
    pub kind: ResourceMethodKind,
}

/// A `resource` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct ResourceDecl {
    #[parse(punct(Kw<TokResource>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Resource name.
    pub name: Ident,
    /// Body, either `;` or methods.
    pub body: ResourceBody,
}

/// A type definition inside an interface or world.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum TypeDefinition {
    /// `resource`
    Resource(ResourceDecl),
    /// `variant`
    Variant(VariantDecl),
    /// `record`
    Record(RecordDecl),
    /// `flags`
    Flags(FlagsDecl),
    /// `enum`
    Enum(EnumDecl),
    /// `type`
    TypeAlias(TypeAliasDecl),
}

/// One name imported by a `use` statement, optionally renamed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct UseName {
    /// Original name.
    pub name: Ident,
    /// Optional `as name` rename.
    pub rename: Option<UseRename>,
}

/// The `as name` part of a `use` item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct UseRename {
    #[parse(punct(Kw<TokAs>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _as: (),
    /// New local name.
    pub name: Ident,
}

/// A `use interface.{a, b as c};` item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct UseItem {
    #[parse(punct(Kw<TokUse>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// The interface being used.
    pub path: UsePath,
    #[parse(punct(Dot))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _dot: (),
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub names: Vec<UseName>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// The kind of an interface item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum InterfaceItemKind {
    /// A `use` item.
    Use(UseItem),
    /// A type definition.
    Type(TypeDefinition),
    /// A function item.
    Function(Function),
}

/// A single item inside an interface.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct InterfaceItem {
    /// Feature gates attached to this item.
    pub gates: Vec<FeatureGate>,
    /// Optional external id.
    pub external_id: Option<ExternalIdAttribute>,
    /// The item itself.
    pub kind: InterfaceItemKind,
}

/// An `interface name { ... }` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct Interface {
    /// Feature gates attached to the interface.
    pub gates: Vec<FeatureGate>,
    #[parse(punct(Kw<TokInterface>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Interface name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    pub items: Vec<InterfaceItem>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}
