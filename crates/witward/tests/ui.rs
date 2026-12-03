//! Runs the `wit-parser` UI test suite (vendored under `tests/ui`) against
//! `witward`.
//!
//! Test discovery mirrors `wit-parser`'s own `tests/all.rs`: every directory
//! is one test case and every `.wit` file is one test case. The expectations
//! come from the layout of the vendored suite:
//!
//! * cases below `tests/ui/parse-fail` are expected to be rejected
//! * every other case is expected to be accepted
//!
//! The runner deliberately only compares whether a case is accepted or
//! rejected. `witward` currently parses individual files rather than a whole
//! package, so a directory is checked by parsing all of its `.wit` files.
//! `.wat` and `.wasm` cases are not included because they exercise decoding a
//! WIT package from WebAssembly, which is outside `witward`'s text parser.
//!
//! Run the suite with:
//!
//!     cargo test -p witward --test ui
//!
//! An argument can be passed as well to filter, based on path, which test to
//! run:
//!
//!     cargo test -p witward --test ui -- accessors.wit

use libtest_mimic::{Arguments, Trial};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

const UI_DIR: &str = "tests/ui";
const PARSE_FAIL_DIR: &str = "parse-fail";

fn main() {
    let tests = find_tests();

    let mut trials = Vec::new();
    for test in tests {
        let trial = Trial::test(format!("{test:?}"), move || {
            run_case(&test).map_err(|error| error.into())
        });
        trials.push(trial);
    }

    libtest_mimic::run(&Arguments::from_args(), trials).exit();
}

/// Recursively finds all test cases in the vendored UI suite.
///
/// This follows `wit-parser`'s discovery: directories are test cases and are
/// not descended into during discovery, while `parse-fail` is discovered
/// separately so its cases do not get nested under the directory itself.
fn find_tests() -> Vec<PathBuf> {
    let mut tests = Vec::new();
    find_tests_in(Path::new(UI_DIR), &mut tests);
    find_tests_in(Path::new(UI_DIR).join(PARSE_FAIL_DIR).as_path(), &mut tests);
    tests.sort();
    tests
}

fn find_tests_in(path: &Path, tests: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));

    for entry in entries {
        let entry = entry
            .unwrap_or_else(|error| panic!("failed to read entry in {}: {error}", path.display()));
        let path = entry.path();

        if path.file_name() == Some(OsStr::new(PARSE_FAIL_DIR)) {
            continue;
        }

        let file_type = entry.file_type().unwrap_or_else(|error| {
            panic!("failed to read file type of {}: {error}", path.display())
        });

        if file_type.is_dir() {
            tests.push(path);
            continue;
        }

        if path.extension() == Some(OsStr::new("wit")) {
            tests.push(path);
        }
    }
}

/// Checks one test case against its expectation from the wit-parser suite.
fn run_case(test: &Path) -> Result<(), String> {
    let expects_failure = test
        .components()
        .any(|component| component.as_os_str() == OsStr::new(PARSE_FAIL_DIR));

    match (expects_failure, check_case(test)) {
        (true, Err(_)) => Ok(()),
        (true, Ok(())) => Err(format!(
            "wit-parser expects this case to be rejected, but witward accepted it: {}",
            test.display()
        )),
        (false, Ok(())) => Ok(()),
        (false, Err(error)) => Err(format!(
            "wit-parser expects this case to be accepted, but witward rejected it:\n{error}"
        )),
    }
}

/// Parses a single test case.
///
/// A file test is parsed directly. A directory test parses every `.wit` file
/// below that directory because `witward` does not yet resolve packages across
/// multiple files.
fn check_case(test: &Path) -> Result<(), String> {
    if !test.is_dir() {
        return check_file(test);
    }

    let mut files = Vec::new();
    find_wit_files(test, &mut files);
    files.sort();

    if files.is_empty() {
        return Err(format!("no .wit files found in {}", test.display()));
    }

    let mut errors = Vec::new();
    for file in files {
        if let Err(error) = check_file(&file) {
            errors.push(error);
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn check_file(path: &Path) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: failed to read file: {error}", path.display()))?;

    let result = match witward::parse_file(&source) {
        Ok(res) => res,
        Err(err) => return Err(format!("{}: failed to parse file: {err}", path.display())),
    };

    let json_path = path.join("json");
    if json_path.exists() {
        let expected_json = fs::read_to_string(&json_path)
            .map_err(|error| format!("{}: failed to read json file: {error}", json_path.display()))?;

        let actual_json = serde_json::to_string_pretty(&result)
            .map_err(|error| format!("{}: failed to serialize result to json: {error}", path.display()))?;

        if expected_json != actual_json {
            return Err(format!(
                "{}: parsed result does not match expected json:\nexpected:\n{expected_json}\nactual:\n{actual_json}",
                path.display()
            ));
        }
    }

    Ok(())
}

/// Recursively collects `.wit` files inside a directory test.
fn find_wit_files(path: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));

    for entry in entries {
        let entry = entry
            .unwrap_or_else(|error| panic!("failed to read entry in {}: {error}", path.display()));
        let path = entry.path();

        let file_type = entry.file_type().unwrap_or_else(|error| {
            panic!("failed to read file type of {}: {error}", path.display())
        });

        if file_type.is_dir() {
            find_wit_files(&path, files);
        } else if path.extension() == Some(OsStr::new("wit")) {
            files.push(path);
        }
    }
}
