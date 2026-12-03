use witward::*;

// ------------------------------------------------------------------------
// Paths
// ------------------------------------------------------------------------

#[test]
fn parses_unqualified_and_qualified_paths() {
    let unqualified = Path::parse("types").expect("path");
    assert_eq!(unqualified.segments, vec![Ident::new("types")]);
    assert!(unqualified.items.is_empty());
    assert!(!unqualified.is_qualified());
    assert_eq!(unqualified.name().map(Ident::as_str), Some("types"));

    let qualified = Path::parse("wasi:http/types@1.0.0").expect("path");
    assert_eq!(
        qualified.segments,
        vec![Ident::new("wasi"), Ident::new("http")]
    );
    assert_eq!(qualified.items, vec![Ident::new("types")]);
    assert!(qualified.is_qualified());
    assert_eq!(qualified.name().map(Ident::as_str), Some("types"));
    assert_eq!(qualified.version.as_ref().unwrap().to_string(), "1.0.0");
}

#[test]
fn paths_with_multiple_slash_segments_work() {
    let path = Path::parse("a:b/c/d/e").expect("path");
    assert_eq!(path.segments, vec![Ident::new("a"), Ident::new("b")]);
    assert_eq!(
        path.items,
        vec![Ident::new("c"), Ident::new("d"), Ident::new("e")]
    );
    assert_eq!(path.name().map(Ident::as_str), Some("e"));
}

#[test]
fn rejects_empty_or_keyword_path_segments() {
    assert!(Path::parse("").is_err());
    assert!(Path::parse("package").is_err());
    assert!(Path::parse("wasi:interface/types").is_err());
    assert!(Path::parse("wasi:http/").is_err());
    assert!(Path::parse("wasi::http/types").is_err());
}
