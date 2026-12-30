//! `devflow hook pre-tool-use` before the agent changes a file. The events are given as text.

use std::fs;
use std::io;

use crate::hook_checks::Code;
use crate::hook_tool::{event, quoted, try_answer};
use crate::repository::TempDir;
use crate::task_verify::{GREEN, PROOF, started, tests};

const TASKS: &str = "docs/plan/E02-payment/tasks.md";

fn project(name: &str) -> io::Result<TempDir> {
    let dir = started(name, &tests(&GREEN))?;
    fs::write(
        dir.path().join("docs/coding-standards.md"),
        "# Coding standards\n\nStatus: accepted (2026-12-21)\n\n- one\n",
    )?;
    fs::write(
        dir.path().join("AGENTS.md"),
        "<!-- devflow:start (x) -->\nOne agent.\n<!-- devflow:end -->\n\nMy part.\n",
    )?;
    dir.commit_all()?;
    Ok(dir)
}

fn path(dir: &TempDir, file: &str) -> String {
    dir.path().join(file).display().to_string()
}

fn write(dir: &TempDir, file: &str, content: &str) -> io::Result<(String, String)> {
    let input = format!(
        "{{\"file_path\":{},\"content\":{}}}",
        quoted(&path(dir, file)),
        quoted(content)
    );
    try_answer(dir, &event(dir, "Write", &input, Some("claude-opus-5-5")))
}

fn edit(dir: &TempDir, file: &str, from: &str, to: &str) -> io::Result<(String, String)> {
    let input = format!(
        "{{\"file_path\":{},\"old_string\":{},\"new_string\":{}}}",
        quoted(&path(dir, file)),
        quoted(from),
        quoted(to)
    );
    try_answer(dir, &event(dir, "Edit", &input, Some("claude-opus-5-5")))
}

#[test]
fn e07_t04_c1_what_a_command_writes_is_denied_to_a_hand() {
    let dir = project("edit-deny").unwrap();
    let (word, why) = edit(
        &dir,
        TASKS,
        "A wrong card is refused.",
        "A card is refused.",
    )
    .unwrap();
    assert_eq!(
        (word.as_str(), why.contains("criteria")),
        ("deny", true),
        "{why}"
    );
    let (word, _) = edit(&dir, TASKS, "- [ ] E02-T01-C1", "- [x] E02-T01-C1").unwrap();
    assert_eq!(word, "deny");
    let (word, _) = edit(&dir, TASKS, "status: in_progress", "status: completed").unwrap();
    assert_eq!(word, "deny");
    let (word, why) = write(&dir, PROOF, "# a proof").unwrap();
    assert_eq!(word, "deny", "{why}");
    assert!(why.contains("a proof that devflow wrote"), "{why}");
    for file in [
        ".devflow/version",
        ".git/hooks/pre-commit",
        ".git/devflow/rights",
        "CLAUDE.md",
        ".claude/settings.json",
    ] {
        let (word, why) = write(&dir, file, "x").unwrap();
        assert_eq!(word, "deny", "{file}: {why}");
    }
    let (word, why) = edit(&dir, "AGENTS.md", "One agent.", "Many agents.").unwrap();
    assert_eq!(word, "deny", "{why}");
    // A changed edit by several steps at once.
    let multi = format!(
        "{{\"file_path\":{},\"edits\":[{{\"old_string\":\"A payment is made.\",\"new_string\":\"x\"}},{{\"old_string\":\"status: in_progress\",\"new_string\":\"status: verified\"}}]}}",
        quoted(&path(&dir, TASKS))
    );
    let (word, _) = try_answer(
        &dir,
        &event(&dir, "MultiEdit", &multi, Some("claude-opus-5-5")),
    )
    .unwrap();
    assert_eq!(word, "deny");
    // A name that leads there by `..` is the same file.
    let sneaky = format!("{}/src/../.devflow/version", dir.path().display());
    let input = format!("{{\"file_path\":{},\"content\":\"x\"}}", quoted(&sneaky));
    let (word, _) =
        try_answer(&dir, &event(&dir, "Write", &input, Some("claude-opus-5-5"))).unwrap();
    assert_eq!(word, "deny");
    assert_eq!(
        fs::read_to_string(dir.path().join(".devflow/version")).unwrap(),
        concat!(env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn e07_t04_c2_a_change_of_a_check_or_of_what_was_approved_is_asked() {
    let dir = project("edit-ask").unwrap();
    let config = ".devflow/config.yml";
    let (word, why) = edit(&dir, config, "lint: sh check.sh lint", "lint: sh other.sh").unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(
        why.contains("the command of `lint` changes or goes"),
        "{why}"
    );
    let (word, _) = edit(
        &dir,
        config,
        "dependency_scan: none",
        "dependency_scan: none\n  screen: no screens",
    )
    .unwrap();
    assert_eq!(word, "ask");
    let (word, why) = edit(&dir, "docs/coding-standards.md", "- one", "- two").unwrap();
    assert_eq!(word, "ask", "{why}");
    let (word, why) = edit(&dir, "AGENTS.md", "My part.", "Other part.").unwrap();
    assert_eq!(word, "ask", "{why}");
    // A command that is filled in where there is none, and lines beside the checks, are free.
    let (word, _) = edit(
        &dir,
        config,
        "dependency_scan: none",
        "dependency_scan: none\ntemporary:\n  - tmp/",
    )
    .unwrap();
    assert_eq!(word, "none");
}

#[test]
fn e27_t06_c1_a_write_that_cannot_be_read_is_asked_with_its_line_and_which_text_it_is() {
    let dir = project("edit-unreadable").unwrap();
    let old = "dependency_scan: none";
    let (word, why) = edit(&dir, ".devflow/config.yml", old, &format!("{old}\nx: 1")).unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("the new text cannot be read"), "{why}");
    assert!(why.contains("config.yml:"), "{why}");
    assert!(why.contains("unknown key 'x'"), "{why}");
}

#[test]
fn e27_t03_c3_a_change_of_the_list_run_is_asked_through_the_hook_and_a_free_one_is_not() {
    let dir = project("edit-run").unwrap();
    let config = ".devflow/config.yml";
    let old = "dependency_scan: none";
    let (word, why) = edit(&dir, config, old, &format!("{old}\nrun:\n  - ls")).unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("`run`"), "{why}");
    // The file is created with an entry: asked as well.
    fs::remove_file(dir.path().join(config)).unwrap();
    let (word, why) = write(&dir, config, "checks:\n  lint:\nrun:\n  - ls\n").unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("`run`"), "{why}");
    // Without an entry, a new file is free.
    let (word, why) = write(&dir, config, "checks:\n  lint:\nrun:\n").unwrap();
    assert_eq!(word, "none", "{why}");
}

#[test]
fn e27_t03_c3_a_write_that_leaves_the_list_as_it_is_is_not_asked() {
    let dir = project("edit-run-same").unwrap();
    let config = ".devflow/config.yml";
    let old = "dependency_scan: none";
    let with = format!("{old}\nrun:\n  - ls\n  - make test");
    fs::write(
        dir.path().join(config),
        fs::read_to_string(dir.path().join(config))
            .unwrap()
            .replace(old, &with),
    )
    .unwrap();
    dir.commit_all().unwrap();
    let (word, why) = edit(&dir, config, "  - ls", "  - ls").unwrap();
    assert_eq!(word, "none", "{why}");
    let (word, why) = edit(
        &dir,
        config,
        &with,
        &format!("{with}\ntemporary:\n  - tmp/"),
    )
    .unwrap();
    assert_eq!(word, "none", "{why}");
    let (word, why) = edit(&dir, config, "  - make test", "  - make other").unwrap();
    assert_eq!(word, "ask", "{why}");
}

#[test]
fn e07_t04_c3_every_other_edit_is_left_alone() {
    let dir = project("edit-free").unwrap();
    for file in [
        "src/main.rs",
        "README.md",
        "docs/plan/E02-payment/epic.md",
        "sub/AGENTS.md",
        "examples/.devflow/version",
        "src/docs/plan/E02-payment/proofs/T01.md",
        "fixtures/.git/hooks/pre-commit",
    ] {
        let (word, why) = write(&dir, file, "x").unwrap();
        assert_eq!((word.as_str(), why.as_str()), ("none", ""), "{file}");
    }
    // The criteria of a task that is only planned may be written, and so may a note.
    let (word, why) = edit(
        &dir,
        TASKS,
        "- [ ] E02-T02-C1: A payment is made.",
        "- [ ] E02-T02-C1: A payment is made at once.",
    )
    .unwrap();
    assert_eq!((word.as_str(), why.as_str()), ("none", ""));
    // A file outside the project is no business of devflow.
    let outside = TempDir::new("edit-outside").unwrap();
    let input = format!(
        "{{\"file_path\":{},\"content\":\"x\"}}",
        quoted(
            &outside
                .path()
                .join(".devflow/version")
                .display()
                .to_string()
        )
    );
    let (word, _) =
        try_answer(&dir, &event(&dir, "Write", &input, Some("claude-opus-5-5"))).unwrap();
    assert_eq!(word, "none");
    // Without a path the hook cannot see what is changed, and asks.
    let (word, _) = try_answer(
        &dir,
        &event(
            &dir,
            "Write",
            "{\"content\":\"x\"}",
            Some("claude-opus-5-5"),
        ),
    )
    .unwrap();
    assert_eq!(word, "ask");
}

#[test]
fn e27_t02_c4_a_change_of_when_is_asked_and_a_write_that_keeps_it_is_not() -> io::Result<()> {
    let dir = project("edit-when")?;
    let config = ".devflow/config.yml";
    let (word, why) = edit(
        &dir,
        config,
        "dependency_scan: none",
        "dependency_scan: none\nwhen:\n  lint: epic",
    )?;
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("`when`"), "{why}");
    let path = dir.path().join(config);
    let text = fs::read_to_string(&path)?;
    fs::write(&path, format!("{text}when:\n  lint: epic\n"))?;
    dir.commit_all()?;
    let (word, why) = edit(&dir, config, "  lint: epic", "  lint: task")?;
    assert_eq!(word, "ask", "{why}");
    let (word, why) = edit(
        &dir,
        config,
        "dependency_scan: none",
        "dependency_scan: none\ntemporary:\n  - tmp/",
    )?;
    assert_eq!(word, "none", "{why}");
    Ok(())
}

#[test]
fn e28_t08_c3_an_edit_that_sets_a_check_to_a_command_that_does_nothing_is_blocked() {
    let dir = project("edit-nothing").unwrap();
    let config = ".devflow/config.yml";
    for to in ["lint: true", "lint: exit 0", "lint: echo ok"] {
        let (word, why) = edit(&dir, config, "lint: sh check.sh lint", to).unwrap();
        assert_eq!(word, "deny", "{to}: {why}");
        assert!(why.contains("does nothing"), "{why}");
    }
    // A real command that starts with these words is only asked, as every change of a command.
    let (word, why) = edit(
        &dir,
        config,
        "lint: sh check.sh lint",
        "lint: true && sh check.sh",
    )
    .unwrap();
    assert_eq!(word, "ask", "{why}");
}

#[test]
fn e28_t08_c5_a_first_command_is_asked_once_and_a_write_with_nothing_new_is_not() {
    let dir = project("edit-first").unwrap();
    let config = ".devflow/config.yml";
    for first in ["version: sh v.sh\nchecks:\n", "setup: make\nchecks:\n"] {
        let (word, why) = edit(&dir, config, "checks:\n", first).unwrap();
        assert_eq!(word, "ask", "{why}");
        assert!(why.contains("first time"), "{why}");
    }
    let (word, why) = edit(&dir, config, "checks:\n", "# a note\nchecks:\n").unwrap();
    assert_eq!(word, "none", "{why}");
    fs::remove_file(dir.path().join(config)).unwrap();
    let (word, why) = write(&dir, config, "checks:\n  lint: sh check.sh lint\n").unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("first time"), "{why}");
}

#[test]
fn e28_c9_e28_t09_c1_a_check_that_does_nothing_is_no_check_and_a_first_command_is_asked() {
    let commands = ["true", "test -d .", "exit 0", "test -d ."];
    let dir = crate::hook_branches::project_with("e28-c9-commit", commands).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    dir.write_code("code.txt", "good").unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    for part in [
        "`true` does nothing",
        "`exit 0` does nothing",
        "not_applicable",
    ] {
        assert!(message.contains(part), "{part}: {message}");
    }

    let dir = project("e28-c9-edit").unwrap();
    let config = ".devflow/config.yml";
    let (word, why) = edit(&dir, config, "lint: sh check.sh lint", "lint: echo ok").unwrap();
    assert_eq!(word, "deny", "{why}");
    let (word, why) = edit(&dir, config, "checks:\n", "setup: make\nchecks:\n").unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("first time"), "{why}");
}
