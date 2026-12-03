//! Worlds, imports/exports, inline interfaces, and includes.

use super::*;

/// An inline interface written directly in a world `import` or `export`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct InlineInterface {
    #[parse(punct(Kw<TokInterface>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    pub items: Vec<InterfaceItem>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// A function `extern-type`, including its terminating semicolon.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct FunctionExtern {
    /// Function signature.
    pub ty: FunctionType,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// A use-path `extern-type`, including its terminating semicolon.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct PathExtern {
    /// Interface path.
    pub path: UsePath,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// The type of an `import`/`export` item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum ExternType {
    /// A bare function.
    Function(FunctionExtern),
    /// An inline interface.
    Interface(InlineInterface),
    /// A named interface.
    Path(PathExtern),
}

/// An `import name: extern-type` or `export name: extern-type` item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct NamedImportExport {
    /// Plain name.
    pub name: Ident,
    #[parse(punct(Colon))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _colon: (),
    /// The imported/exported item type.
    pub ty: ExternType,
}

/// Whether a world member is imported or exported.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum Direction {
    /// `import`
    Import(
        #[parse(punct(Kw<TokImport>))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
    /// `export`
    Export(
        #[parse(punct(Kw<TokExport>))]
        #[cfg_attr(feature = "serde", serde(skip))]
        (),
    ),
}

/// The body of a world `import` or `export`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ImportExportItem {
    /// `name: extern-type`
    Named(NamedImportExport),
    /// `use-path;`
    Path(UsePath),
}

/// A world `import` or `export`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImportExport {
    /// Import or export.
    pub direction: Direction,
    /// The item being imported/exported.
    pub item: ImportExportItem,
}

fn starts_with_adjacent_colon<'a, I>(after_ident: I) -> ParseResult<Option<I>>
where
    I: ParseOffsetInput<'a>,
{
    let Some(after_colon) = after_ident.strip_prefix(":")? else {
        return Ok(None);
    };

    // `a:b` is a single qualified-path token, while `a: b` is a plain name
    // followed by an extern type.  Only the fused spelling is treated as a
    // path here.
    if after_colon.trim_start().input_len() == after_colon.input_len() {
        Ok(Some(after_colon))
    } else {
        Ok(None)
    }
}

impl<'a, I> Parse<'a, I> for ImportExport
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let (direction, rest) = Direction::parse_with_context(input, context)?;
        let rest = rest.trim_start();

        // A qualified path such as `wasi:http/handler` is lexed as one token.
        let fused_path = match Ident::parse_with_context(rest, context) {
            Ok((_, after_ident)) => starts_with_adjacent_colon(after_ident)?.is_some(),
            Err(error) if error.is_fatal() => return Err(error),
            Err(_) => false,
        };

        if fused_path {
            let (path, rest) = UsePath::parse_with_context(rest, context)?;
            let (_, rest) = Ws::<Semi>::parse_with_context(rest, context)?;
            return Ok((
                Self {
                    direction,
                    item: ImportExportItem::Path(path),
                },
                rest,
            ));
        }

        match NamedImportExport::parse_with_context(rest, context) {
            Ok((named, rest)) => {
                return Ok((
                    Self {
                        direction,
                        item: ImportExportItem::Named(named),
                    },
                    rest,
                ));
            }
            Err(error) if error.is_fatal() => return Err(error),
            Err(_) => {}
        }

        let (path, rest) = UsePath::parse_with_context(rest, context)?;
        let (_, rest) = Ws::<Semi>::parse_with_context(rest, context)?;
        Ok((
            Self {
                direction,
                item: ImportExportItem::Path(path),
            },
            rest,
        ))
    }
}

/// The `as` rename inside an `include ... with { ... }`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct IncludeRename {
    /// Existing plain name.
    pub from: Ident,
    #[parse(punct(Kw<TokAs>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _as: (),
    /// New plain name.
    pub to: Ident,
}

/// The `with { ... }` clause of an `include`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct IncludeWith {
    #[parse(punct(Kw<TokWith>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    #[parse(separated0(Comma))]
    pub renames: Vec<IncludeRename>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}

/// An `include path;` or `include path with { ... };` item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct Include {
    #[parse(punct(Kw<TokInclude>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// Included world.
    pub path: UsePath,
    /// Optional rename clause.
    pub with: Option<IncludeWith>,
    #[parse(punct(Semi))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _semi: (),
}

/// The kind of a world item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub enum WorldItemKind {
    /// `include ...;`
    Include(Include),
    /// `import ...;` or `export ...;`
    ImportExport(ImportExport),
    /// `use ...;`
    Use(UseItem),
    /// A type definition.
    Type(TypeDefinition),
}

/// A single item inside a world.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct WorldItem {
    /// Feature gates attached to this item.
    pub gates: Vec<FeatureGate>,
    /// Optional external id (applies to imports and exports).
    pub external_id: Option<ExternalIdAttribute>,
    /// The item itself.
    pub kind: WorldItemKind,
}

/// A `world name { ... }` definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Parse)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[parse(ws_all)]
pub struct World {
    /// Feature gates attached to the world.
    pub gates: Vec<FeatureGate>,
    #[parse(punct(Kw<TokWorld>))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _keyword: (),
    /// World name.
    pub name: Ident,
    #[parse(punct(LBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _open: (),
    pub items: Vec<WorldItem>,
    #[parse(punct(RBrace))]
    #[cfg_attr(feature = "serde", serde(skip))]
    _close: (),
}
