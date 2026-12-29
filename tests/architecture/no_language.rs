//! The program knows no language, no test tool and no report format, Rust included (E27-T05).
//! What belongs to a language stands in `.devflow/config.yml` or in a script of the project.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Tools of a language, tools of a test and formats of a report. A name is found in any case,
/// and only as a whole word: `npm_` holds `npm`, `scargo` holds none.
const NAMES: &[&str] = &[
    "cargo",
    "rustc",
    "rustfmt",
    "rustup",
    "clippy",
    "llvm",
    "tarpaulin",
    "nextest",
    "npm",
    "npx",
    "yarn",
    "pnpm",
    "pytest",
    "pip",
    "pipenv",
    "poetry",
    "jest",
    "mocha",
    "vitest",
    "junit",
    "xunit",
    "lcov",
    "cobertura",
    "jacoco",
    "gradle",
    "maven",
    "mvn",
    "gcov",
    "phpunit",
    "rspec",
    "dotnet",
    "eslint",
    "prettier",
    "ruff",
    "mypy",
    "tsc",
    "cmake",
    "bundler",
    "rake",
    "composer",
    "go test",
    "unittest",
    "istanbul",
    "nyc",
    "coverage.py",
];

/// The only places where a name stays, each with its reason. They are cut out before the search,
/// and only as the whole text.
const ALLOWED: [(&str, &str); 2] = [
    (
        "env!(\"CARGO_PKG_VERSION\")",
        "a fact of the build of devflow itself: its own version, not a rule for a project",
    ),
    (
        "Form(\"npm\", \"npm_\", Chars::Word, 36)",
        "the prefix of a credential that the secret scan must find, not a rule for a tool",
    ),
];

/// The source without its tests: they may use any tool as an example of input.
fn without_tests(source: &str) -> &str {
    source
        .split_once("#[cfg(test)]\nmod tests")
        .map_or(source, |(code, _)| code)
}

fn without_allowed(source: &str) -> String {
    ALLOWED
        .iter()
        .fold(source.to_owned(), |text, (allowed, _)| {
            text.replace(allowed, " ")
        })
}

/// The names that the text holds as whole words.
fn named_in(source: &str) -> Vec<&'static str> {
    let text = without_allowed(without_tests(source)).to_lowercase();
    let is_edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    NAMES
        .iter()
        .copied()
        .filter(|name| {
            text.match_indices(name).any(|(at, _)| {
                is_edge(text[..at].chars().next_back())
                    && is_edge(text[at + name.len()..].chars().next())
            })
        })
        .collect()
}

fn files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(files(&path)?);
        } else {
            found.push(path);
        }
    }
    Ok(found)
}

#[test]
fn e27_t05_c1_no_file_of_src_names_a_tool_of_a_language() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut checked, mut found) = (0, Vec::new());
    for file in files(&src).unwrap() {
        let Ok(source) = fs::read_to_string(&file) else {
            continue;
        };
        checked += 1;
        for name in named_in(&source) {
            found.push(format!("{}: names '{name}'", file.display()));
        }
    }
    assert!(checked > 0, "no file was checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn e27_t05_c1_the_text_of_the_kit_is_checked_too() {
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core/kit");
    let found: Vec<_> = files(&kit)
        .unwrap()
        .into_iter()
        .filter(|file| file.extension().is_none_or(|extension| extension != "rs"))
        .collect();
    assert!(found.len() >= 3, "{found:?}");
    let config = fs::read_to_string(kit.join("config.yml")).unwrap();
    assert!(!config.is_empty() && named_in(&config).is_empty());
}

#[test]
fn e27_t05_c1_a_planted_name_is_found() {
    for (source, expected) in [
        ("let tool = \"cargo\";", "cargo"),
        ("// run `npm test` here", "npm"),
        ("Form(\"npm\", \"npm_\", Chars::Word, 37)", "npm"),
        ("let file = \"target/lcov.info\";", "lcov"),
        ("if report.ends_with(\"JUnit.xml\") {}", "junit"),
        ("\"rustfmt\" | \"rustc\"", "rustc"),
        (
            "env!(\"CARGO_PKG_VERSION\"); let tool = \"Cargo\";",
            "cargo",
        ),
        ("# prepares go test runs", "go test"),
        ("env!(\"CARGO_PKG_NAME\")", "cargo"),
    ] {
        let found = named_in(source);
        assert!(found.contains(&expected), "{source}: {found:?}");
    }
}

#[test]
fn e27_t05_c1_a_name_inside_another_word_is_no_name() {
    for source in [
        "let scargo = 1;",
        "a tapestry of nycto",
        "pipeline",
        "cargos",
    ] {
        assert!(named_in(source).is_empty(), "{source}");
    }
}

#[test]
fn e27_t05_c1_the_build_facts_of_devflow_and_the_tests_are_left_out() {
    let source = "const VERSION: &str = env!(\"CARGO_PKG_VERSION\");\n\n\
                  #[cfg(test)]\nmod tests {\n    const T: &str = \"cargo test\";\n}\n";
    assert!(named_in(source).is_empty());
    for (allowed, reason) in ALLOWED {
        assert!(!reason.is_empty() && !allowed.is_empty());
    }
}

#[test]
fn e27_t05_c1_the_cut_of_the_tests_hides_no_code() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in files(&src).unwrap() {
        if file.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        let after = &source[without_tests(&source).len()..];
        // The module of the tests holds no item at the left edge. A line of a text in it may.
        let items = [
            "fn ", "pub ", "use ", "impl ", "struct ", "enum ", "const ", "static ", "#[",
        ];
        let code_after = after
            .lines()
            .skip(2)
            .any(|line| items.iter().any(|item| line.starts_with(item)));
        assert!(!code_after, "{}: code follows the tests", file.display());
    }
}
