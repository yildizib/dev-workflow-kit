//! The layers of decision record 0006: who may use whom.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Every layer with the layers it may use.
const LAYERS: [(&str, &[&str]); 4] = [
    ("formats", &[]),
    ("core", &["formats"]),
    ("adapters", &["core", "formats"]),
    ("cli", &["adapters", "core", "formats"]),
];

/// The layers without files, processes, network, environment or clock.
const PURE: [&str; 2] = ["formats", "core"];
const OUTSIDE_WORLD: [&str; 5] = ["fs", "process", "net", "env", "time"];

/// What is wrong in one source file of `layer`.
fn violations(layer: &str, source: &str) -> Vec<String> {
    let Some((_, allowed)) = LAYERS.iter().find(|(name, _)| *name == layer) else {
        return vec![format!("'{layer}' is not a layer of decision record 0006")];
    };
    let code = without_comments(source);
    let mut found = Vec::new();
    for root in ["crate", "super", "devflow"] {
        for used in names_after(&code, root) {
            let is_layer = LAYERS.iter().any(|(name, _)| *name == used);
            if is_layer && used != layer && !allowed.contains(&used.as_str()) {
                found.push(format!("{layer} uses {used}"));
            }
        }
    }
    if PURE.contains(&layer) {
        for used in names_after(&code, "std") {
            if OUTSIDE_WORLD.contains(&used.as_str()) {
                found.push(format!("{layer} uses std::{used}"));
            }
        }
    }
    found
}

fn without_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The names that directly follow `root::`, also inside `root::{a, b::{c}}`.
fn names_after(code: &str, root: &str) -> Vec<String> {
    let compact: String = code.split_whitespace().collect::<Vec<_>>().join(" ");
    let compact = compact.replace(" ::", "::").replace(":: ", "::");
    let path = format!("{root}::");
    let mut names = Vec::new();
    for (start, _) in compact.match_indices(&path) {
        let before = compact[..start].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let rest = &compact[start + path.len()..];
        match rest.strip_prefix('{') {
            Some(group) => names.extend(group_names(group)),
            None => names.push(first_name(rest)),
        }
    }
    names
}

/// The first name of every entry of a `{...}` group, up to its closing brace.
fn group_names(group: &str) -> Vec<String> {
    let (mut names, mut depth, mut entry) = (Vec::new(), 0_usize, String::new());
    for c in group.chars() {
        match c {
            '}' if depth == 0 => break,
            ',' if depth == 0 => names.push(first_name(&std::mem::take(&mut entry))),
            _ => {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                entry.push(c);
            }
        }
    }
    names.push(first_name(&entry));
    names
}

fn first_name(text: &str) -> String {
    text.trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

fn rust_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(files)
}

#[test]
fn e01_t02_c1_the_source_keeps_the_direction_of_the_layers() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut checked = 0;
    let mut found = Vec::new();
    for file in rust_files(&src).unwrap() {
        let inside = file.strip_prefix(&src).unwrap();
        if inside == Path::new("main.rs") || inside == Path::new("lib.rs") {
            continue;
        }
        let first = Path::new(inside.iter().next().unwrap());
        let layer = first.file_stem().unwrap().to_string_lossy();
        let source = fs::read_to_string(&file).unwrap();
        checked += 1;
        for violation in violations(&layer, &source) {
            found.push(format!("{}: {violation}", inside.display()));
        }
    }
    assert!(checked > 0, "no source file was checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn e01_t02_c1_a_use_against_the_direction_is_found() {
    for (layer, source, expected) in [
        ("core", "use crate::adapters::git;", "core uses adapters"),
        (
            "core",
            "use crate::{\n    formats::json,\n    cli::Exit,\n};",
            "core uses cli",
        ),
        ("formats", "use super::core::Epic;", "formats uses core"),
        (
            "adapters",
            "fn f() { crate::cli::run() }",
            "adapters uses cli",
        ),
        ("core", "use std::{fmt, fs::File};", "core uses std::fs"),
        (
            "formats",
            "use std::process::Command;",
            "formats uses std::process",
        ),
        (
            "helpers",
            "",
            "'helpers' is not a layer of decision record 0006",
        ),
    ] {
        assert_eq!(violations(layer, source), [expected], "{layer}: {source}");
    }
}

#[test]
fn e01_t02_c1_an_allowed_use_passes() {
    for (layer, source) in [
        ("cli", "use crate::{adapters::git, core::Epic, formats};"),
        (
            "adapters",
            "use crate::core::Epic;\nuse std::process::Command;",
        ),
        ("core", "use crate::formats::{json, xml};\nuse std::fmt;"),
        ("core", "// use crate::cli::Exit;"),
    ] {
        assert!(violations(layer, source).is_empty(), "{layer}: {source}");
    }
}
