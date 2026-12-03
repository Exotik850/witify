//! Semantic versions and package/interface paths.

use super::*;

/// A semantic version.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Version {
    /// Major version component.
    pub major: u64,
    /// Minor version component.
    pub minor: u64,
    /// Patch version component.
    pub patch: u64,
    /// Optional dot-separated pre-release identifiers.
    pub pre_release: Option<String>,
    /// Optional dot-separated build identifiers.
    pub build: Option<String>,
}

fn parse_numeric_identifier<'a, I>(input: I) -> ParseResult<Option<(u64, I)>>
where
    I: ParseOffsetInput<'a>,
{
    let (digits, rest) = input.take_while(|c: char| c.is_ascii_digit())?;

    if digits.is_empty() {
        return Ok(None);
    }

    if digits.len() > 1 && digits.starts_with('0') {
        return Err(ParseError::custom(
            "semver numeric identifiers may not have leading zeroes",
        ));
    }

    let value = digits
        .parse::<u64>()
        .map_err(|_| ParseError::custom("semver component is too large"))?;

    Ok(Some((value, rest)))
}

fn parse_dot_identifiers<'a, I>(input: I, numeric: bool) -> ParseResult<(String, I)>
where
    I: ParseOffsetInput<'a>,
{
    let mut identifiers = Vec::new();
    let mut cursor = input;

    loop {
        let (identifier, rest) =
            cursor.take_while(|c: char| c.is_ascii_alphanumeric() || c == '-')?;

        if identifier.is_empty() {
            return Err(ParseError::custom(
                "expected a semver pre-release/build identifier",
            ));
        }

        if numeric
            && identifier.chars().all(|c| c.is_ascii_digit())
            && identifier.len() > 1
            && identifier.starts_with('0')
        {
            return Err(ParseError::custom(
                "semver numeric identifiers may not have leading zeroes",
            ));
        }

        identifiers.push(identifier.into_owned());

        let Some(after_dot) = rest.strip_prefix(".")? else {
            cursor = rest;
            break;
        };
        cursor = after_dot
    }

    Ok((identifiers.join("."), cursor))
}

impl<'a, I> Parse<'a, I> for Version
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let input = input.trim_start();

        let Some((major, rest)) = parse_numeric_identifier(input)? else {
            return Err(ParseError::custom("expected a semver major version"));
        };
        let (_, rest) = Ws::<Dot>::parse_with_context(rest, context)?;
        let Some((minor, rest)) = parse_numeric_identifier(rest)? else {
            return Err(ParseError::custom("expected a semver minor version"));
        };
        let (_, rest) = Ws::<Dot>::parse_with_context(rest, context)?;
        let Some((patch, rest)) = parse_numeric_identifier(rest)? else {
            return Err(ParseError::custom("expected a semver patch version"));
        };

        let (pre_release, rest) = match rest.strip_prefix("-")? {
            Some(after_dash) => {
                let (value, rest) = parse_dot_identifiers(after_dash, true)?;
                (Some(value), rest)
            }
            None => (None, rest),
        };

        let (build, rest) = match rest.strip_prefix("+")? {
            Some(after_plus) => {
                let (value, rest) = parse_dot_identifiers(after_plus, false)?;
                (Some(value), rest)
            }
            None => (None, rest),
        };

        Ok((
            Self {
                major,
                minor,
                patch,
                pre_release,
                build,
            },
            rest,
        ))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre_release {
            write!(f, "-{pre}")?;
        }
        if let Some(build) = &self.build {
            write!(f, "+{build}")?;
        }
        Ok(())
    }
}

/// A package, interface, or world path such as `wasi:clocks/monotonic-clock@1.0.0`.
///
/// `segments` holds the `:`-separated parts and `items` holds the
/// `/`-separated parts.  For an unqualified name the first vector contains the
/// name and the second is empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Path {
    /// Identifiers separated by `:`.
    pub segments: Vec<Ident>,
    /// Identifiers separated by `/`.
    pub items: Vec<Ident>,
    /// Optional `@version` suffix.
    pub version: Option<Version>,
}

impl Path {
    /// Returns whether this path contains a package qualifier.
    #[must_use]
    pub fn is_qualified(&self) -> bool {
        self.segments.len() > 1 || !self.items.is_empty()
    }

    /// Returns the final identifier in the path.
    #[must_use]
    pub fn name(&self) -> Option<&Ident> {
        self.items.last().or_else(|| self.segments.last())
    }

    /// Iterates over all identifiers in source order.
    pub fn identifiers(&self) -> impl Iterator<Item = &Ident> {
        self.segments.iter().chain(self.items.iter())
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for segment in &self.segments {
            if !first {
                f.write_str(":")?;
            }
            first = false;
            write!(f, "{segment}")?;
        }
        for item in &self.items {
            f.write_str("/")?;
            write!(f, "{item}")?;
        }
        if let Some(version) = &self.version {
            write!(f, "@{version}")?;
        }
        Ok(())
    }
}

/// Alias used by package declarations.
pub type PackageName = Path;
/// Alias used by `use`, `import`, `export`, and `include` statements.
pub type UsePath = Path;

impl<'a, I> Parse<'a, I> for Path
where
    I: ParseOffsetInput<'a>,
{
    fn parse_with_context(input: I, context: &mut ParseOffsetContext) -> ParseResult<(Self, I)> {
        let (first, mut rest) = Ident::parse_with_context(input, context)?;

        let mut segments = vec![first];

        loop {
            match Ws::<Colon>::parse_with_context(rest, context) {
                Ok((_, after_colon)) => {
                    let (segment, next) = Ident::parse_with_context(after_colon, context)?;
                    segments.push(segment);
                    rest = next;
                }
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => break,
            }
        }

        let mut items = Vec::new();

        loop {
            match Ws::<Slash>::parse_with_context(rest, context) {
                Ok((_, after_slash)) => {
                    let (item, next) = Ident::parse_with_context(after_slash, context)?;
                    items.push(item);
                    rest = next;
                }
                Err(error) if error.is_fatal() => return Err(error),
                Err(_) => break,
            }
        }

        let (version, rest) = match Ws::<At>::parse_with_context(rest, context) {
            Ok((_, after_at)) => {
                let (version, rest) = Version::parse_with_context(after_at, context)?;
                (Some(version), rest)
            }
            Err(error) if error.is_fatal() => return Err(error),
            Err(_) => (None, rest),
        };

        Ok((
            Self {
                segments,
                items,
                version,
            },
            rest,
        ))
    }
}
