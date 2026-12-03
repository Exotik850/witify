//! Primitive, compound, and handle types.

use super::*;

/// The primitive (bulk) types in WIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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

fn keyword_opt<'a, I, T>(input: I, context: &mut ParseOffsetContext) -> ParseResult<Option<I>>
where
    I: ParseOffsetInput<'a>,
    T: Token + Copy,
{
    match Ws::<Kw<T>>::parse_with_context(input, context) {
        Ok((_, rest)) => Ok(Some(rest)),
        Err(error) if error.is_fatal() => Err(error),
        Err(_) => Ok(None),
    }
}

fn optional_type_argument<'a, I>(
    input: I,
    context: &mut ParseOffsetContext,
) -> ParseResult<(Option<Box<Type>>, I)>
where
    I: ParseOffsetInput<'a>,
{
    match Ws::<Lt>::parse_with_context(input, context) {
        Ok((_, rest)) => {
            let (ty, rest) = Type::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            Ok((Some(Box::new(ty)), rest))
        }
        Err(error) if error.is_fatal() => Err(error),
        Err(_) => Ok((None, input)),
    }
}

impl<'a, I> Parse<'a, I> for MapKey
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        macro_rules! key {
            ($token:ty, $key:ident) => {
                if let Some(rest) = keyword_opt::<_, $token>(input, context)? {
                    return Ok((Self::$key, rest));
                }
            };
        }

        key!(TokU8, U8);
        key!(TokU16, U16);
        key!(TokU32, U32);
        key!(TokU64, U64);
        key!(TokS8, S8);
        key!(TokS16, S16);
        key!(TokS32, S32);
        key!(TokS64, S64);
        key!(TokChar, Char);
        key!(TokBool, Bool);
        key!(TokString, String);

        Err(ParseError::custom(
            "expected a map key type (u8, u16, u32, u64, s8, s16, s32, s64, char, bool, or string)",
        ))
    }
}

impl<'a, I> Parse<'a, I> for Type
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let input = input.trim_start();

        macro_rules! primitive {
            ($token:ty, $primitive:ident) => {
                if let Some(rest) = keyword_opt::<_, $token>(input, context)? {
                    return Ok((Self::Primitive(PrimitiveType::$primitive), rest));
                }
            };
        }

        primitive!(TokU8, U8);
        primitive!(TokU16, U16);
        primitive!(TokU32, U32);
        primitive!(TokU64, U64);
        primitive!(TokS8, S8);
        primitive!(TokS16, S16);
        primitive!(TokS32, S32);
        primitive!(TokS64, S64);
        primitive!(TokF32, F32);
        primitive!(TokF64, F64);
        primitive!(TokChar, Char);
        primitive!(TokBool, Bool);
        primitive!(TokString, String);

        if let Some(rest) = keyword_opt::<_, TokList>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (element, rest) = Self::parse_with_context(rest, context)?;

            let (length, rest) = match Ws::<Comma>::parse_with_context(rest, context) {
                Ok((_, after_comma)) => {
                    let (length, rest) = Ws::<u64>::parse_with_context(after_comma, context)?;
                    (Some(length.into_inner()), rest)
                }
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => (None, rest),
            };

            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((
                Self::List {
                    element: Box::new(element),
                    length,
                },
                rest,
            ));
        }

        if let Some(rest) = keyword_opt::<_, TokTuple>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (first, mut rest) = Self::parse_with_context(rest, context)?;
            let mut items = vec![first];

            loop {
                let after_comma = match Ws::<Comma>::parse_with_context(rest, context) {
                    Ok((_, after_comma)) => after_comma,
                    Err(error) if error.is_fatal() => return Err(error),
                    Err(_) => break,
                };

                match Self::parse_with_context(after_comma, context) {
                    Ok((item, next)) => {
                        items.push(item);
                        rest = next;
                    }
                    Err(error) if error.is_fatal() => return Err(error),
                    Err(_) => {
                        // Permit a trailing comma before `>`.
                        rest = after_comma;
                        break;
                    }
                }
            }

            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((Self::Tuple(items), rest));
        }

        if let Some(rest) = keyword_opt::<_, TokOption>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (inner, rest) = Self::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((Self::Option(Box::new(inner)), rest));
        }

        if let Some(rest) = keyword_opt::<_, TokResult>(input, context)? {
            let after_lt = match Ws::<Lt>::parse_with_context(rest, context) {
                Ok((_, after_lt)) => after_lt,
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => {
                    return Ok((
                        Self::Result {
                            ok: None,
                            err: None,
                        },
                        rest,
                    ));
                }
            };

            let (ok, mut rest) = match Ws::<TokUnderscore>::parse_with_context(after_lt, context) {
                Ok((_, after_underscore)) => (None, after_underscore),
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => {
                    let (ok, rest) = Self::parse_with_context(after_lt, context)?;
                    (Some(Box::new(ok)), rest)
                }
            };

            let (err, rest_after) = match Ws::<Comma>::parse_with_context(rest, context) {
                Ok((_, after_comma)) => {
                    match Ws::<TokUnderscore>::parse_with_context(after_comma, context) {
                        Ok((_, after_underscore)) => (None, after_underscore),
                        Err(error) if error.is_fatal() => return Err(error),
                        Err(_) => {
                            let (err, rest) = Self::parse_with_context(after_comma, context)?;
                            (Some(Box::new(err)), rest)
                        }
                    }
                }
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => (None, rest),
            };
            rest = rest_after;

            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((Self::Result { ok, err }, rest));
        }

        if let Some(rest) = keyword_opt::<_, TokMap>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (key, rest) = MapKey::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Comma>::parse_with_context(rest, context)?;
            let (value, rest) = Self::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((
                Self::Map {
                    key,
                    value: Box::new(value),
                },
                rest,
            ));
        }

        if let Some(rest) = keyword_opt::<_, TokFuture>(input, context)? {
            let (inner, rest) = optional_type_argument(rest, context)?;
            return Ok((Self::Future(inner), rest));
        }

        if let Some(rest) = keyword_opt::<_, TokStream>(input, context)? {
            let (inner, rest) = optional_type_argument(rest, context)?;
            return Ok((Self::Stream(inner), rest));
        }

        if let Some(rest) = keyword_opt::<_, TokBorrow>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (name, rest) = Ident::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((Self::Borrow(name), rest));
        }

        if let Some(rest) = keyword_opt::<_, TokOwn>(input, context)? {
            let (_, rest) = Ws::<Lt>::parse_with_context(rest, context)?;
            let (name, rest) = Ident::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Gt>::parse_with_context(rest, context)?;
            return Ok((Self::Own(name), rest));
        }

        let (name, rest) = Ident::parse_with_context(input, context)?;
        Ok((Self::Named(name), rest))
    }
}
