//! `devflow rights`: what the developer lets the agent do without asking.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;

pub fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    Ok(dir)
}

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

pub fn show(dir: &TempDir) -> io::Result<String> {
    let output = dir.devflow(dir.path(), &["rights", "show"])?;
    let (code, text) = said(&output);
    assert_eq!(code, Some(0), "{text}");
    Ok(text)
}

/// The developer in a terminal of their own types `typed`.
fn change(dir: &TempDir, verb: &str, word: &str, typed: &str) -> io::Result<(Option<i32>, String)> {
    Ok(said(
        &dir.devflow_in_terminal(&["rights", verb, word], typed)?,
    ))
}

fn state_of(text: &str, group: &str, action: &str) -> String {
    let mut lines = text.lines().skip_while(|line| line.trim() != group);
    let found = lines.find(|line| line.trim_start().starts_with(action));
    found
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

#[test]
fn e07_t01_c1_groups_and_single_rights_are_granted_and_revoked_inside_git() {
    let dir = project("rights-grant").unwrap();
    let before = show(&dir).unwrap();
    for (group, action) in [
        ("issue", "open"),
        ("pull-request", "merge"),
        ("git", "push"),
        ("cleanup", "delete"),
    ] {
        assert_eq!(
            state_of(&before, group, action),
            "not granted",
            "{group} {action}\n{before}"
        );
    }

    let (code, text) = change(&dir, "grant", "git", "yes\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let text = show(&dir).unwrap();
    for action in ["commit", "push", "pull"] {
        assert_eq!(state_of(&text, "git", action), "granted", "{text}");
    }
    assert_eq!(state_of(&text, "issue", "open"), "not granted");

    let (code, said) = change(&dir, "revoke", "git:push", "yes\n").unwrap();
    assert_eq!(code, Some(0), "{said}");
    let (code, said) = change(&dir, "grant", "pull-request:merge", "yes\n").unwrap();
    assert_eq!(code, Some(0), "{said}");
    let text = show(&dir).unwrap();
    assert_eq!(state_of(&text, "git", "push"), "not granted", "{text}");
    assert_eq!(state_of(&text, "git", "commit"), "granted", "{text}");
    assert_eq!(
        state_of(&text, "pull-request", "merge"),
        "granted",
        "{text}"
    );
    assert_eq!(
        state_of(&text, "pull-request", "open"),
        "not granted",
        "{text}"
    );

    // The file lies in the git folder, and the working tree is as it was.
    let file = fs::read_to_string(dir.path().join(".git/devflow/rights")).unwrap();
    assert_eq!(file, "pull-request:merge\ngit:commit\ngit:pull\n");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    assert_eq!(dir.git_answer(&["ls-files"]).unwrap(), "README");
}

#[test]
fn e07_t01_c1_a_name_that_is_no_right_is_refused_with_the_names() {
    let dir = project("rights-names").unwrap();
    let (code, text) = change(&dir, "grant", "everything", "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("issue, pull-request, git, cleanup"), "{text}");
    assert!(!dir.path().join(".git/devflow/rights").exists());
}

#[test]
fn e07_t01_c2_only_the_developer_in_a_terminal_that_asks_changes_a_right() {
    let dir = project("rights-developer").unwrap();
    let file = dir.path().join(".git/devflow/rights");
    // A command of the agent, even in a terminal that answers.
    let output = dir
        .devflow_in_terminal_as_agent(&["rights", "grant", "git"], "yes\n")
        .unwrap();
    let (code, text) = said(&output);
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("only the developer can grant a right"),
        "{text}"
    );
    assert!(!file.exists());
    // No terminal at all.
    let (code, text) = said(
        &dir.devflow(dir.path(), &["rights", "grant", "git"])
            .unwrap(),
    );
    assert_eq!(code, Some(1), "{text}");
    assert!(!file.exists());
    // An answer that is not yes.
    let (code, text) = change(&dir, "grant", "git", "no\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("Nothing was changed."), "{text}");
    assert!(!file.exists());
    // Revoking is the same step.
    change(&dir, "grant", "git", "yes\n").unwrap();
    let output = dir
        .devflow_in_terminal_as_agent(&["rights", "revoke", "git"], "yes\n")
        .unwrap();
    assert_eq!(said(&output).0, Some(1));
    assert_eq!(state_of(&show(&dir).unwrap(), "git", "push"), "granted");
}

#[test]
fn e07_t01_c3_the_list_names_what_no_right_opens() {
    let dir = project("rights-never").unwrap();
    let text = show(&dir).unwrap();
    assert!(
        text.contains("Always the developer's, whatever is granted:\n  tags\n  releases\n"),
        "{text}"
    );
    assert!(text.contains("  granting and revoking rights\n"), "{text}");
    assert!(
        text.contains("Always blocked, also for the developer's grant:\n  force push\n"),
        "{text}"
    );
    assert!(text.contains("  skipping hooks\n"), "{text}");
    // Also with every right granted.
    for group in ["issue", "pull-request", "git", "cleanup"] {
        change(&dir, "grant", group, "yes\n").unwrap();
    }
    let text = show(&dir).unwrap();
    assert!(
        text.contains("  force push\n") && text.contains("  tags\n"),
        "{text}"
    );
}
