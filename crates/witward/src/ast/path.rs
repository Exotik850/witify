//! Semantic versions and package/interface paths.

use super::*;

/// A semantic version.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

        match rest.strip_prefix(".")? {
            Some(after_dot) => cursor = after_dot,
            None => {
                cursor = rest;
                break;
            }
        }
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
