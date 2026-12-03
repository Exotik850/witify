//! WIT lexical tokens.
//!
//! These are the keyword and punctuation tokens from the WIT text format.
//! Keyword tokens are normally consumed through [`typeward::combinators::Kw`]
//! so that `interface` does not accidentally match the prefix of
//! `interface-name`.

use typeward::define_tokens;

define_tokens!(
    // Reserved words.
    TokAs, "as";
    TokAsync, "async";
    TokBool, "bool";
    TokBorrow, "borrow";
    TokChar, "char";
    TokConstructor, "constructor";
    TokEnum, "enum";
    TokExport, "export";
    TokF32, "f32";
    TokF64, "f64";
    TokFlags, "flags";
    TokFrom, "from";
    TokFunc, "func";
    TokFuture, "future";
    TokImport, "import";
    TokInclude, "include";
    TokInterface, "interface";
    TokList, "list";
    TokMap, "map";
    TokOption, "option";
    TokOwn, "own";
    TokPackage, "package";
    TokRecord, "record";
    TokResource, "resource";
    TokResult, "result";
    TokS8, "s8";
    TokS16, "s16";
    TokS32, "s32";
    TokS64, "s64";
    TokStatic, "static";
    TokStream, "stream";
    TokString, "string";
    TokTuple, "tuple";
    TokType, "type";
    TokU8, "u8";
    TokU16, "u16";
    TokU32, "u32";
    TokU64, "u64";
    TokUse, "use";
    TokVariant, "variant";
    TokWith, "with";
    TokWorld, "world";

    // Contextual words used by accessors and feature gates.
    TokGet, "get";
    TokSet, "set";
    TokExternalId, "external-id";
    TokFeature, "feature";
    TokVersion, "version";
    TokUnstable, "unstable";
    TokSince, "since";
    TokDeprecated, "deprecated";

    // Punctuation that is not already in `typeward::literals`.
    TokArrow, "->";
    TokUnderscore, "_";
);
