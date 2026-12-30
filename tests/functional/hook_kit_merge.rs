//! `devflow hook pre-tool-use`: the merge of a `kit/` branch is the developer's, by a pull
//! request and by a local `git merge` or `git pull`. A stand-in `gh` gives the two branches of a
//! pull request; the hook never starts the command itself.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::hook_tool::{shell, try_answer};
use crate::repository::TempDir;

/// Answers `gh pr view N --json baseRefName,headRefName` with the base and the head that the
/// number stands for: 1 is a feature into `develop`, 2 a `kit/` branch into `develop`, 3 a `kit/`
/// branch into `main`, 4 a feature into `main`. Any other number is an error of the host.
const GH: &str = r#"#!/bin/sh
case "$1 $2 $3 $4 $5" in
  "pr view 1 --json baseRefName,headRefName") printf 'develop\nfeature/E01-T01-x\n' ;;
  "pr view 2 --json baseRefName,headRefName") printf 'develop\nkit/devflow-update\n' ;;
  "pr view 3 --json baseRefName,headRefName") printf 'main\nkit/devflow-install\n' ;;
  "pr view 4 --json baseRefName,headRefName") printf 'main\nfeature/E01-T01-x\n' ;;
  *) echo "no such pull request" >&2; exit 1 ;;
esac
"#;

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=epic/E01-x"])?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), "trackers: github\n")?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    dir.script("bin/gh", GH)?;
    let folder = dir.path().join(".git/devflow");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("rights"),
        "git:commit\ngit:push\ngit:pull\npull-request:merge\n",
    )?;
    Ok(dir)
}

/// The answer of the hook to a command, with the stand-in `gh` first in the path.
fn answer(dir: &TempDir, command: &str) -> io::Result<(String, String)> {
    let bin = dir.path().join("bin");
    let path = std::env::var("PATH").unwrap_or_default();
    let mut child = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["hook", "pre-tool-use"])
        .env("PATH", format!("{}:{path}", bin.display()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(shell(dir, command).as_bytes())?;
    }
    let output = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    // The same words that `try_answer` reads, from the text of this run.
    let word = ["allow", "ask", "deny"]
        .into_iter()
        .find(|word| text.contains(&format!("\"permissionDecision\":\"{word}\"")))
        .unwrap_or("none");
    Ok((word.to_owned(), text))
}

#[test]
fn e28_t06_c1_the_merge_of_a_pull_request_from_a_kit_branch_is_asked_with_the_right_granted() {
    let dir = project("kit-merge-c1").unwrap();
    for command in [
        "gh pr merge 2 --squash",
        "gh pr merge --squash 2",
        "gh pr merge 3 --merge",
    ] {
        let (word, text) = answer(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command}: {text}");
    }
    let (_, text) = answer(&dir, "gh pr merge 2 --squash").unwrap();
    assert!(text.contains("`kit/` branch"), "{text}");
}

#[test]
fn e28_t06_c1_a_second_merge_in_the_line_is_not_judged_by_the_first() {
    let dir = project("kit-merge-c1-two").unwrap();
    for command in [
        "gh pr merge 1 --squash && gh pr merge 2 --squash",
        "gh pr merge 1 --squash; gh pr merge 2 --squash",
        "gh pr merge 1 --squash;gh pr merge 2 --squash",
        "gh pr merge 1 --squash&&gh pr merge 2 --squash",
        "gh pr merge 1 --squash\ngh pr merge 2 --squash",
        "(gh pr merge 1 --squash)&&(gh pr merge 2 --squash)",
        "gh pr merge 2 --squash || gh pr merge 1 --squash",
    ] {
        let (word, text) = answer(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command:?}: {text}");
    }
}

#[test]
fn e28_t06_c1_a_number_of_an_option_does_not_choose_the_pull_request() {
    let dir = project("kit-merge-c1-option").unwrap();
    for command in [
        "gh pr merge --body 1 2 --squash",
        "gh pr merge -t 1 2",
        "gh pr merge 1 2",
    ] {
        let (word, text) = answer(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command:?}: {text}");
    }
}

#[test]
fn e28_t06_c2_the_merge_of_another_head_into_develop_is_not_asked_more_than_before() {
    let dir = project("kit-merge-c2").unwrap();
    let (word, text) = answer(&dir, "gh pr merge 1 --squash").unwrap();
    assert_eq!(word, "allow", "{text}");
    // Into `main` it is asked, as before.
    let (word, text) = answer(&dir, "gh pr merge 4 --squash").unwrap();
    assert_eq!(word, "ask", "{text}");
}

#[test]
fn e28_t06_c3_a_merge_whose_head_cannot_be_found_is_asked() {
    let dir = project("kit-merge-c3").unwrap();
    // The host fails for this number, and there is no number at all.
    for command in ["gh pr merge 9 --squash", "gh pr merge --squash"] {
        let (word, text) = answer(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command}: {text}");
    }
}

#[test]
fn e28_t06_c5_a_local_merge_or_pull_of_a_kit_branch_is_asked_with_the_rights_granted() {
    let dir = project("kit-merge-c5").unwrap();
    for command in [
        "git merge kit/devflow-update",
        "git merge --no-ff origin/kit/devflow-update",
        "git merge refs/remotes/origin/kit/devflow-update",
        "git pull origin kit/devflow-update",
        "git pull --rebase upstream refs/heads/kit/x:kit/x",
    ] {
        let (word, why) = try_answer(&dir, &shell(&dir, command)).unwrap();
        assert_eq!(word, "ask", "{command}: {why}");
        assert!(why.contains("`kit/` branch"), "{command}: {why}");
    }
    for command in ["git merge develop", "git pull origin develop", "git pull"] {
        let (word, why) = try_answer(&dir, &shell(&dir, command)).unwrap();
        assert_eq!(word, "allow", "{command}: {why}");
    }
}

#[test]
fn e28_c7_e28_t09_c1_a_merge_of_a_kit_branch_is_always_asked_by_a_pull_request_and_by_git() {
    let dir = project("e28-c7").unwrap();
    for command in ["gh pr merge 2 --squash", "gh pr merge 3 --merge"] {
        let (word, text) = answer(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command}: {text}");
    }
    let (word, text) = answer(&dir, "gh pr merge 1 --squash").unwrap();
    assert_eq!(word, "allow", "{text}");
    for branch in ["epic/E01-x", "develop"] {
        if branch == "develop" {
            dir.git(&["checkout", "--quiet", "-b", "develop"]).unwrap();
        }
        for command in [
            "git merge kit/devflow-update",
            "git pull origin kit/devflow-update",
        ] {
            let (word, why) = try_answer(&dir, &shell(&dir, command)).unwrap();
            assert_eq!(word, "ask", "{branch}: {command}: {why}");
        }
    }
}
