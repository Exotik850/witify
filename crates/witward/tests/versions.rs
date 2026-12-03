use witward::*;

// ------------------------------------------------------------------------
// Versions
// ------------------------------------------------------------------------

#[test]
fn parses_valid_semver_versions() {
    for source in [
        "0.0.0",
        "1.2.3",
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-0",
        "1.0.0+build",
        "1.0.0+001",
        "1.0.0-alpha.1+build.5",
    ] {
        let version = Version::parse(source).unwrap_or_else(|error| panic!("{source}: {error}"));
        assert_eq!(version.to_string(), source);
    }
}

#[test]
fn rejects_invalid_semver_versions() {
    for source in [
        "1",
        "1.0",
        "01.0.0",
        "1.00.0",
        "1.0.00",
        "1.0.0-",
        "1.0.0-01",
        "1.0.0-alpha..1",
        "1.0.0+",
        "1.0.0+build..1",
        "1.0.0!",
    ] {
        assert!(
            Version::parse(source).is_err(),
            "{source:?} should not parse"
        );
    }
}
