//! `devflow init` and the agent tools that the developer chooses.

use std::fs;
use std::io;
use std::process::Output;

use crate::init::{COMMITTED, files, init};
use crate::repository::TempDir;

fn init_with(dir: &TempDir, args: &[&str]) -> io::Result<Output> {
    let mut all = vec!["init"];
    all.extend_from_slice(args);
    dir.devflow_with_name(dir.path(), &all)
}

fn committed(dir: &TempDir) -> io::Result<Vec<String>> {
    let list = dir.git_answer(&["ls-tree", "-r", "--name-only", "HEAD"])?;
    Ok(list.lines().map(str::to_owned).collect())
}

#[test]
fn e17_t03_c1_the_chosen_tools_get_their_guide_and_their_hooks_in_the_first_commit() {
    let dir = TempDir::new("init-codex").unwrap();
    let output = init_with(&dir, &["--agent", "codex"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let paths = committed(&dir).unwrap();
    assert!(paths.contains(&".codex/hooks.json".to_owned()), "{paths:?}");
    assert!(paths.contains(&"AGENTS.md".to_owned()), "{paths:?}");
    // Codex reads AGENTS.md: no guide of Claude Code is written for it.
    assert!(!paths.contains(&"CLAUDE.md".to_owned()), "{paths:?}");
    let hooks = fs::read_to_string(dir.path().join(".codex/hooks.json")).unwrap();
    assert!(hooks.contains("devflow hook pre-tool-use codex"), "{hooks}");
}

#[test]
fn e17_t03_c1_several_tools_are_named_by_commas_or_by_more_flags() {
    let dir = TempDir::new("init-all").unwrap();
    let output = init_with(&dir, &["--agent=claude,codex", "--agent", "opencode"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let paths = committed(&dir).unwrap();
    for file in [
        "CLAUDE.md",
        ".claude/settings.json",
        ".codex/hooks.json",
        ".opencode/plugins/devflow.js",
    ] {
        assert!(paths.contains(&file.to_owned()), "{file}: {paths:?}");
    }
}

#[test]
fn e17_t03_c1_a_name_that_the_registry_does_not_know_is_refused_and_nothing_is_written() {
    let dir = TempDir::new("init-unknown").unwrap();
    let before = files(dir.path()).unwrap();
    let output = init_with(&dir, &["--agent", "mystery"]).unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("'mystery' is not an agent that devflow knows")
            && said.contains("the agents are: claude, codex, opencode"),
        "{said}"
    );
    assert_eq!(files(dir.path()).unwrap(), before);
    assert!(!dir.path().join(".git").exists());
    let output = init_with(&dir, &["--agent"]).unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e17_t03_c1_a_project_with_commits_gets_the_hooks_beside_what_its_hooks_file_holds() {
    let dir = TempDir::new("init-existing-hooks").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=main"])
        .unwrap();
    fs::create_dir_all(dir.path().join(".claude")).unwrap();
    fs::write(
        dir.path().join(".claude/settings.json"),
        "{\"model\": \"mine\"}\n",
    )
    .unwrap();
    fs::write(dir.path().join("code.txt"), "code\n").unwrap();
    dir.commit_all().unwrap();
    let output = init_with(&dir, &["--agent", "claude"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"]).unwrap(),
        "kit/devflow-install"
    );
    let settings = fs::read_to_string(dir.path().join(".claude/settings.json")).unwrap();
    assert!(settings.contains("\"model\": \"mine\""), "{settings}");
    assert!(settings.contains("devflow hook pre-tool-use"), "{settings}");
    let changed = dir
        .git_answer(&["show", "--name-only", "--format=", "HEAD"])
        .unwrap();
    assert!(changed.contains(".claude/settings.json"), "{changed}");
}

#[test]
fn e17_t03_c2_without_a_choice_a_project_gets_what_it_got_before() {
    let dir = TempDir::new("init-before").unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(committed(&dir).unwrap().join("\n"), COMMITTED);
    assert!(!dir.path().join(".claude/settings.json").exists());
    assert!(!dir.path().join(".codex").exists());
    assert!(!dir.path().join(".opencode").exists());
}

#[test]
fn e14_t02_c2_the_product_document_names_the_three_adapters_and_not_one_first_agent() {
    let plan = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/devflow-product-plan.md"
    ))
    .unwrap();
    assert!(!plan.contains("Claude Code is the first one supported"));
    assert!(!plan.contains("(Claude Code first)"));
    assert!(plan.contains("Claude Code, Codex and OpenCode are supported"));
}
