//! `scripts/github-proof.sh`: the `gh` write commands tried in a throwaway repository. A stand-in
//! `gh` answers and a bare repository on disk takes the place of the remote.

use std::fs;
use std::io;

use crate::repository::TempDir;

/// Answers as GitHub would. `GH_PRIVATE` is `true`, `false` or `missing` (the repository cannot be
/// read). Every call is written down with its arguments one by one.
const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
count() { n=$(cat "$GH_STATE/$1" 2>/dev/null || echo 0); n=$((n+1)); echo $n > "$GH_STATE/$1"; echo $n; }
case "$1 $2" in
  "repo view")
    [ "$GH_PRIVATE" = missing ] && { echo "not found" >&2; exit 1; }
    echo "$GH_PRIVATE" ;;
  "repo clone") git clone --quiet "$GH_REMOTE" "$4" ;;
  "issue create") echo "https://github.com/me/proof/issues/$(count issues)" ;;
  "issue close")
    state="CLOSED COMPLETED"
    [ "$4" = "--reason" ] && state="CLOSED NOT_PLANNED"
    echo "$state" > "$GH_STATE/issue-$3" ;;
  "issue view") cat "$GH_STATE/issue-$3" ;;
  "pr create") echo "https://github.com/me/proof/pull/$(count pulls)" ;;
  "pr merge") echo "${4#--}" > "$GH_STATE/pull-$3" ;;
  "pr view")
    case "$5" in
      state) echo MERGED ;;
      mergeCommit) echo "sha-$3" ;;
    esac ;;
  "api "*)
    kind=$(cat "$GH_STATE/pull-${2##*-}")
    if [ "$kind" = squash ]; then echo 1; else echo 2; fi ;;
esac
"#;

const OWN: &str = "https://example.invalid/me/shop.git";

/// A project that pushes to `me/shop`, holds the script and the stand-in `gh`, and has a bare
/// repository to stand for the throwaway one.
fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    dir.git(&["remote", "add", "origin", OWN])?;
    dir.script(
        "scripts/github-proof.sh",
        include_str!("../../scripts/github-proof.sh"),
    )?;
    dir.script("bin/gh", GH)?;
    dir.git(&["init", "--quiet", "--bare", "remote.git"])?;
    fs::create_dir(dir.path().join("state"))?;
    Ok(dir)
}

/// Runs the script for `repository` with `gh` answering that the repository is `private`.
fn run(dir: &TempDir, repository: &str, private: &str) -> io::Result<(Option<i32>, String)> {
    let bin = dir.path().join("bin");
    let output = dir
        .command("sh", dir.path())
        .args(["scripts/github-proof.sh", repository])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join("gh.log"))
        .env("GH_STATE", dir.path().join("state"))
        .env("GH_REMOTE", dir.path().join("remote.git"))
        .env("GH_PRIVATE", private)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join("gh.log")).unwrap_or_default()
}

#[test]
fn e11_t01_c1_the_script_runs_the_write_commands_with_the_arguments_of_devflow() {
    let dir = project("proof-steps").unwrap();
    let (code, text) = run(&dir, "me/proof", "true").unwrap();
    assert_eq!(code, Some(0), "{text}");
    for step in [
        "step: pull request merged with --squash",
        "step: pull request merged with --merge",
        "step: issue closed\n",
        "step: issue closed as not planned",
        "ok: merged with --merge as one commit with 2 parent(s)",
        "ok: merged with --squash as one commit with 1 parent(s)",
        "ok: issue 2 is CLOSED NOT_PLANNED",
        "Every step worked in me/proof.",
    ] {
        assert!(text.contains(step), "{step:?} missing in:\n{text}");
    }
    let log = calls(&dir);
    for call in [
        "pr|merge|1|--squash|--match-head-commit|",
        "pr|merge|2|--merge|--match-head-commit|",
        "issue|close|1|--comment|",
        "issue|close|2|--reason|not planned|--comment|",
    ] {
        assert!(log.contains(call), "{call:?} missing in:\n{log}");
    }
}

#[test]
fn e11_t01_c1_a_step_that_github_answers_wrongly_stops_the_script() {
    let dir = project("proof-wrong").unwrap();
    // The stand-in gives every commit one parent, so the commit of `--merge` is not a merge commit.
    let wrong = GH.replace(
        "then echo 1; else echo 2; fi",
        "then echo 1; else echo 1; fi",
    );
    dir.script("bin/gh", &wrong).unwrap();
    let (code, text) = run(&dir, "me/proof", "true").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("FAILED: the commit of --merge has 1 parents, expected 2"),
        "{text}"
    );
}

#[test]
fn e11_t01_c2_the_script_refuses_the_repository_the_project_pushes_to() {
    let dir = project("proof-own").unwrap();
    for name in ["me/shop", "ME/Shop"] {
        let (code, text) = run(&dir, name, "true").unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("refused: "), "{text}");
        assert!(
            text.contains("is a repository this project pushes to"),
            "{text}"
        );
    }
    let log = calls(&dir);
    assert!(!log.contains("create") && !log.contains("merge"), "{log}");
}

#[test]
fn e11_t01_c2_the_script_refuses_a_repository_that_is_not_private() {
    let dir = project("proof-public").unwrap();
    let (code, text) = run(&dir, "me/proof", "false").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("refused: me/proof is not private"), "{text}");
    let log = calls(&dir);
    assert!(!log.contains("create") && !log.contains("merge"), "{log}");
}

#[test]
fn e11_t01_c2_the_script_refuses_a_repository_it_cannot_read_and_a_wrong_name() {
    let dir = project("proof-unknown").unwrap();
    let (code, text) = run(&dir, "me/proof", "missing").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("refused: me/proof cannot be read"), "{text}");
    let (code, text) = run(&dir, "proof", "true").unwrap();
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains("usage: scripts/github-proof.sh"), "{text}");
}
