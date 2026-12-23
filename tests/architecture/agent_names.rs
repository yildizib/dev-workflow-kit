//! The core knows no agent tool by name (decision record 0009): not the tool, not its files, not
//! its variables and not its tools. What belongs to a tool lies in its adapter.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use devflow::adapters::agents;

/// Names that no file of the core may hold, whatever the registry says. A tool that is added
/// later is caught by the registry; these are the tools that are known to come, and the tool
/// names of the first adapter that the registry cannot list.
const OTHER_TOOLS: [&str; 4] = ["codex", "opencode", "gemini", "copilot"];
const TOOL_NAMES_OF_AN_ADAPTER: [&str; 5] = [
    "NotebookEdit",
    "MultiEdit",
    "TodoWrite",
    "WebFetch",
    "WebSearch",
];

/// What no file of the core may name: words that are found in any case, and words that are
/// found as they are written.
struct Names {
    any_case: Vec<String>,
    exact: Vec<String>,
}

fn names_from_the_registry() -> Names {
    let mut any_case: Vec<String> = OTHER_TOOLS.iter().map(|name| (*name).to_owned()).collect();
    let mut exact: Vec<String> = TOOL_NAMES_OF_AN_ADAPTER
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    for adapter in agents::all() {
        any_case.push(adapter.name().to_lowercase());
        any_case.push(adapter.display_name().to_lowercase());
        exact.push(adapter.hooks_file().to_owned());
        exact.extend(adapter.guide_file().map(str::to_owned));
        exact.extend(adapter.mark().map(str::to_owned));
        exact.extend(
            adapter
                .protected_files()
                .iter()
                .map(|file| file.path.to_owned()),
        );
    }
    any_case.sort();
    any_case.dedup();
    exact.sort();
    exact.dedup();
    Names { any_case, exact }
}

/// The text without the tags of a commit (`AI-<vendor>-<model>`): they name a model, which is
/// no agent tool, and the core shows what such a tag looks like.
fn without_tags(source: &str) -> String {
    let mut out = String::new();
    let mut rest = source;
    while let Some(at) = rest.find("AI-") {
        out.push_str(&rest[..at]);
        let tag = &rest[at..];
        let end = tag
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '`' | '\'' | '\\' | ',' | ')'))
            .unwrap_or(tag.len());
        rest = &tag[end..];
    }
    out.push_str(rest);
    out
}

/// The names of `names` that the source holds.
fn named_in(source: &str, names: &Names) -> Vec<String> {
    let text = without_tags(source);
    let lower = text.to_lowercase();
    let mut found = Vec::new();
    for name in &names.any_case {
        if lower.contains(name.as_str()) {
            found.push(name.clone());
        }
    }
    for name in &names.exact {
        if text.contains(name.as_str()) {
            found.push(name.clone());
        }
    }
    found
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
fn e16_t06_c1_no_file_of_the_core_names_an_agent_tool() {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core");
    let names = names_from_the_registry();
    assert!(!names.any_case.is_empty() && !names.exact.is_empty());
    let mut checked = 0;
    let mut found = Vec::new();
    for file in rust_files(&core).unwrap() {
        let source = fs::read_to_string(&file).unwrap();
        checked += 1;
        for name in named_in(&source, &names) {
            found.push(format!("{}: names '{name}'", file.display()));
        }
    }
    assert!(checked > 0, "no source file was checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn e16_t06_c1_a_name_of_a_tool_in_the_core_is_found() {
    let names = names_from_the_registry();
    for (source, expected) in [
        ("// the hooks of Claude Code", "claude"),
        (
            "let file = \".claude/settings.json\";",
            ".claude/settings.json",
        ),
        ("let guide = \"CLAUDE.md\";", "CLAUDE.md"),
        (
            "std::env::var(\"CLAUDE_CODE_CHILD_SESSION\")",
            "CLAUDE_CODE_CHILD_SESSION",
        ),
        ("match tool { \"MultiEdit\" => {} }", "MultiEdit"),
        ("// a tool such as Codex", "codex"),
    ] {
        let found = named_in(source, &names);
        assert!(
            found.iter().any(|name| name == expected),
            "{source}: {found:?}"
        );
    }
}

#[test]
fn e16_t06_c1_the_tag_of_a_model_is_no_name_of_a_tool() {
    let names = names_from_the_registry();
    let source = "// for example AI-Anthropic-claude-opus-5-5, or \"AI-Anthropic-claude opus\"";
    assert!(named_in(source, &names).is_empty(), "{source}");
}

#[test]
fn e16_t06_c3_the_guide_for_a_new_adapter_names_what_the_contract_asks() {
    let guide =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/agent-adapters.md"))
            .unwrap();
    let contract =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core/adapter.rs"))
            .unwrap();
    // Every method of the trait is explained in the guide.
    let trait_text = contract
        .split("pub trait Adapter {")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .unwrap();
    let methods: Vec<&str> = trait_text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("fn "))
        .filter_map(|rest| rest.split(['(', '<']).next())
        .collect();
    assert!(methods.len() >= 15, "{methods:?}");
    for method in methods {
        assert!(
            guide.contains(&format!("`{method}`")),
            "the guide does not name `{method}`"
        );
    }
    assert!(
        guide.contains("Plain"),
        "the guide does not name its example"
    );
    assert!(guide.contains("tests/functional/adapter_contract.rs"));
}

#[test]
fn e24_t02_c3_the_kit_names_no_file_of_an_agent_tool() {
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core/kit");
    let mut checked = 0;
    for entry in fs::read_dir(kit).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        checked += 1;
        let names = names_from_the_registry();
        for name in names.any_case.iter() {
            let lower = text.to_lowercase();
            let is_guide_import = path.ends_with("agents.md");
            assert!(
                is_guide_import || !lower.contains(name.as_str()),
                "{}: names '{name}'",
                path.display()
            );
        }
        for adapter in agents::all() {
            for file in adapter.ignored_files() {
                assert!(!text.contains(file), "{}: names '{file}'", path.display());
            }
        }
    }
    assert!(checked > 0, "no file of the kit was checked");
}
