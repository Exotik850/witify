//! Primitive, compound, and handle types.

use super::*;

/// The primitive (bulk) types in WIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrimitiveType {
    /// `u8`
    U8,
    /// `u16`
    U16,
    /// `u32`
    U32,
    /// `u64`
    U64,
    /// `s8`
    S8,
    /// `s16`
    S16,
    /// `s32`
    S32,
    /// `s64`
    S64,
    /// `f32`
    F32,
    /// `f64`
    F64,
    /// `char`
    Char,
    /// `bool`
    Bool,
    /// `string`
    String,
}

/// A key type accepted by `map<K, V>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MapKey {
    /// `u8`
    U8,
    /// `u16`
    U16,
    /// `u32`
    U32,
    /// `u64`
    U64,
    /// `s8`
    S8,
    /// `s16`
    S16,
    /// `s32`
    S32,
    /// `s64`
    S64,
    /// `char`
    Char,
    /// `bool`
    Bool,
    /// `string`
    String,
}

/// A WIT type expression.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    /// A primitive type.
    Primitive(PrimitiveType),
    /// A named type reference (which may refer to a resource handle).
    Named(Ident),
    /// An owning resource handle written as `own<T>`.
    Own(Ident),
    /// A borrowed resource handle written as `borrow<T>`.
    Borrow(Ident),
    /// `list<T>` or `list<T, N>`.
    List {
        /// Element type.
        element: Box<Type>,
        /// Optional fixed length.
        length: Option<u64>,
    },
    /// `tuple<T, ...>`.
    Tuple(Vec<Type>),
    /// `option<T>`.
    Option(Box<Type>),
    /// `result`, `result<T>`, `result<_, E>`, or `result<T, E>`.
    Result {
        /// The `ok` payload, or `None` when written as `_`.
        ok: Option<Box<Type>>,
        /// The `err` payload, or `None` when absent or written as `_`.
        err: Option<Box<Type>>,
    },
    /// `map<K, V>`.
    Map {
        /// Key type.
        key: MapKey,
        /// Value type.
        value: Box<Type>,
    },
    /// `future` or `future<T>`.
    Future(Option<Box<Type>>),
    /// `stream` or `stream<T>`.
    Stream(Option<Box<Type>>),
}

