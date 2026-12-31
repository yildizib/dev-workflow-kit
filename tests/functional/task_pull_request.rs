//! `devflow task finish` with GitHub: the pull request of the task. A stand-in `gh` answers, and
//! it makes real commits in a bare repository that plays GitHub.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_start::{EPIC, FILE, TASKS, project_with};
use crate::task_verify::{CONFIG, GREEN, PROOF, tests};

const EPIC_BRANCH: &str = "epic/E02-payment";
const TASK_BRANCH: &str = "feature/E02-T01-card";

/// The stand-in `gh`. `GH_MODE` says what goes wrong: `down` (no answer), `nocreate` (no pull
/// request can be opened), `nomerge`, `noclose`. It keeps what it knows in `GH_STATE` and
/// merges in the bare repository `GH_REMOTE` as GitHub does: one commit with the tree of the head.
pub const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
S="$GH_STATE"; mkdir -p "$S"
key() { echo "$1" | tr / _; }
git_remote() { git --git-dir="$GH_REMOTE" "$@"; }
case "$1 $2" in
  "repo view")
    if [ "$GH_MODE" = down ]; then echo "error connecting to api.github.com" >&2; exit 1; fi
    echo me/shop ;;
  "pr list")
    shift 2; head=
    while [ $# -gt 0 ]; do [ "$1" = --head ] && { head=$2; shift; }; shift; done
    [ -f "$S/pr-$(key "$head")" ] && cat "$S/pr-$(key "$head")"
    exit 0 ;;
  "pr create")
    shift 2; base=; head=
    while [ $# -gt 0 ]; do
      case "$1" in --base) base=$2; shift;; --head) head=$2; shift;; esac; shift
    done
    if [ "$GH_MODE" = nocreate ]; then echo "boom: no pull request" >&2; exit 1; fi
    n=$(( $(cat "$S/count" 2>/dev/null || echo 0) + 1 )); echo $n > "$S/count"
    echo "$base" > "$S/base-$n"; echo "$head" > "$S/head-$n"
    echo "$n OPEN " > "$S/pr-$(key "$head")"
    echo "https://github.com/me/shop/pull/$n" ;;
  "pr merge")
    n=$3; shift 3; sha=; subject=; body=
    while [ $# -gt 0 ]; do
      case "$1" in --match-head-commit) sha=$2; shift;; --subject) subject=$2; shift;; --body) body=$2; shift;; esac; shift
    done
    if [ "$GH_MODE" = nomerge ]; then echo "boom: no merge" >&2; exit 1; fi
    head=$(cat "$S/head-$n"); base=$(cat "$S/base-$n")
    [ "$(git_remote rev-parse "refs/heads/$head")" = "$sha" ] || { echo "head moved" >&2; exit 1; }
    tree=$(git_remote rev-parse "refs/heads/$head^{tree}")
    parent=$(git_remote rev-parse "refs/heads/$base")
    c=$(printf '%s\n\n%s\n' "$subject" "$body" | GIT_AUTHOR_NAME=gh GIT_AUTHOR_EMAIL=gh@example.com GIT_COMMITTER_NAME=gh GIT_COMMITTER_EMAIL=gh@example.com git_remote commit-tree "$tree" -p "$parent" -F -)
    git_remote update-ref "refs/heads/$base" "$c"
    echo "$n MERGED $c" > "$S/pr-$(key "$head")" ;;
  "run list")
    shift 2; tag=
    while [ $# -gt 0 ]; do [ "$1" = --branch ] && { tag=$2; shift; }; shift; done
    [ -f "$S/run-$(key "$tag")" ] && cat "$S/run-$(key "$tag")" ; exit 0 ;;
  "workflow run")
    shift 2; tag=
    while [ $# -gt 0 ]; do case "$1" in -f) tag=${2#tag=}; shift;; esac; shift; done
    [ "$GH_MODE" = norun ] && exit 0
    n=$(( $(cat "$S/runs" 2>/dev/null || echo 100) + 1 )); echo $n > "$S/runs"
    end="completed ${GH_RUN:-success}"; [ "$GH_RUN" = running ] && end="in_progress "
    f="$S/run-$(key "$tag")"; { echo "$n $end"; cat "$f" 2>/dev/null; } > "$f.new"; mv "$f.new" "$f"
    for a in $GH_ASSETS; do echo "$a" >> "$S/release-$(key "$tag")"; done ;;
  "release view")
    [ -f "$S/release-$(key "$3")" ] || { echo "release not found" >&2; exit 1; }
    cat "$S/release-$(key "$3")" ;;
  "release create")
    tag=$3; shift 3; : > "$S/release-$(key "$tag")"
    while [ $# -gt 0 ]; do
      case "$1" in --verify-tag) ;; --title|--notes-file) shift;; *) basename "$1" >> "$S/release-$(key "$tag")";; esac; shift
    done ;;
  "release upload")
    tag=$3; shift 3
    for a in "$@"; do [ "$a" = --clobber ] || basename "$a" >> "$S/release-$(key "$tag")"; done ;;
  "issue create")
    n=$(( $(cat "$S/issues" 2>/dev/null || echo 0) + 1 )); echo $n > "$S/issues"
    echo "https://github.com/me/shop/issues/$n" ;;
  "issue close")
    if [ "$GH_MODE" = noclose ]; then echo "boom: no close" >&2; exit 1; fi ;;
esac
"#;

const CHECK: &str = r#"#!/bin/sh
echo "$1" >> .git/checks.log
if [ "$1" = tests ]; then . ./tests.sh; fi
"#;

/// A task that is open on its branch, with the stand-in `gh`; `remote` gives it a bare repository
/// as its remote, and `config` is what follows the checks in the configuration.
pub fn project(name: &str, config: &str, remote: bool, issue: &str) -> io::Result<TempDir> {
    let tasks = match issue.is_empty() {
        true => TASKS.to_owned(),
        false => TASKS.replacen("issue: |", &format!("issue: {issue} |"), 1),
    };
    let dir = project_with(name, EPIC, &tasks)?;
    dir.script("bin/gh", GH)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(
        dir.path().join(".devflow/config.yml"),
        format!("{CONFIG}{config}"),
    )?;
    let version = concat!(env!("CARGO_PKG_VERSION"), "\n");
    fs::write(dir.path().join(".devflow/version"), version)?;
    let ignored = "/.devflow/bin/\n/reports/\n/bin/\n/remote.git/\n";
    fs::write(dir.path().join(".gitignore"), ignored)?;
    fs::write(dir.path().join("check.sh"), CHECK)?;
    fs::write(dir.path().join("tests.sh"), tests(&GREEN))?;
    if remote {
        let address = dir.path().join("remote.git").display().to_string();
        dir.git(&["init", "--quiet", "--bare", &address])?;
        dir.git(&["remote", "add", "origin", &address])?;
    }
    dir.commit_all()?;
    Ok(dir)
}

pub fn devflow(dir: &TempDir, mode: &str, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    dir.asked_when_approving(args)?;
    let bin = dir.path().join("bin");
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    for who in ["AUTHOR", "COMMITTER"] {
        command
            .env(format!("GIT_{who}_NAME"), "Test")
            .env(format!("GIT_{who}_EMAIL"), "test@example.com");
    }
    let output = command
        .args(args)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join(".git/gh.log"))
        .env("GH_STATE", dir.path().join(".git/gh-state"))
        .env("GH_REMOTE", dir.path().join("remote.git"))
        .env("GH_MODE", mode)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

/// Starts the task, writes some code, verifies it and commits the proof.
fn work(dir: &TempDir) -> io::Result<()> {
    let (code, text) = devflow(dir, "up", &["task", "start", "E02-T01"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    fs::write(dir.path().join("code.sh"), "echo card\n")?;
    dir.commit_all()?;
    let (code, text) = devflow(dir, "up", &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()
}

pub fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/gh.log")).unwrap_or_default()
}

pub fn remote(dir: &TempDir, args: &[&str]) -> io::Result<String> {
    let address = dir.path().join("remote.git").display().to_string();
    let args = [&["--git-dir", &address][..], args].concat();
    dir.git_answer(&args)
}

/// Where the branches and the working copy stand here.
fn state(dir: &TempDir) -> io::Result<String> {
    let format = "--format=%(refname) %(objectname)";
    let refs = dir.git_answer(&["for-each-ref", format, "refs/heads"])?;
    let head = dir.git_answer(&["symbolic-ref", "HEAD"])?;
    let status = dir.git_answer(&["status", "--porcelain"])?;
    Ok(format!("{refs}\n{head}\n{status}"))
}

fn pr_line(dir: &TempDir) -> String {
    let text = fs::read_to_string(dir.path().join(FILE)).unwrap_or_default();
    let line = text
        .lines()
        .find(|line| line.starts_with("status: completed"));
    line.unwrap_or_default().to_owned()
}

#[test]
fn e06_t04_c1_a_connected_finish_opens_merges_and_closes() {
    let dir = project("pr-finish", "trackers: github\n", true, "github#9").unwrap();
    work(&dir).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (code, text) = devflow(&dir, "up", &["task", "finish"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("(pull request #1 is merged on GitHub)"),
        "{text}"
    );
    assert!(text.contains("Its issue github#9 is closed."), "{text}");

    let log = calls(&dir);
    let create = format!(
        "pr|create|--base|{EPIC_BRANCH}|--head|{TASK_BRANCH}|--title|E02-T01: card|--body|"
    );
    assert!(log.contains(&create), "{log}");
    assert!(log.contains("Goal: A card is saved.\n\n- E02-T01-C1: A wrong card is refused. (green)\n- E02-T01-C2 [epic]: The card is shown. (open)\n\nIssue: #9\n"), "{log}");
    let merge = format!(
        "pr|merge|1|--squash|--match-head-commit|{head}|--subject|E02-T01: card (#1)|--body|"
    );
    assert!(log.contains(&merge), "{log}");
    assert!(
        log.ends_with("issue|close|9|--comment|Done in #1.|\n"),
        "{log}"
    );

    // GitHub made the squash commit, and this machine took it in as it is.
    let merged = remote(&dir, &["rev-parse", &format!("refs/heads/{EPIC_BRANCH}")]).unwrap();
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD~1"]).unwrap(), merged);
    assert_eq!(
        dir.git_answer(&["symbolic-ref", "--short", "HEAD"])
            .unwrap(),
        EPIC_BRANCH
    );
    let subject = remote(&dir, &["log", "-1", "--format=%s", &merged]).unwrap();
    assert_eq!(subject, "E02-T01: card (#1)");
}

#[test]
fn e06_t04_c2_the_number_and_the_merge_commit_are_written_in_a_plan_commit() {
    let dir = project("pr-record", "trackers: github\n", true, "github#9").unwrap();
    work(&dir).unwrap();
    let (code, text) = devflow(&dir, "up", &["task", "finish"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let short = dir
        .git_answer(&["rev-parse", "--short=7", "HEAD~1"])
        .unwrap();
    let expected = format!(
        "status: completed | issue: github#9 | branch: {TASK_BRANCH} | pr: #1 ({short}) | depends: none"
    );
    assert_eq!(pr_line(&dir), expected);
    let files = dir
        .git_answer(&["diff", "--name-only", "HEAD~1", "HEAD"])
        .unwrap();
    assert_eq!(files, FILE);
    let last = dir.git_answer(&["log", "-1", "--format=%s"]).unwrap();
    assert_eq!(last, "E02: Record T01 as completed");
    assert!(
        text.contains(&format!(
            "Next step: `git push origin {EPIC_BRANCH}`, then `devflow task clean`."
        )),
        "{text}"
    );
}

#[test]
fn e06_t04_c3_without_a_connection_the_merge_is_made_here_and_the_pull_request_pends() {
    let cases = [
        (
            "pr-local-remote-less",
            "trackers: github\n",
            false,
            "down",
            "pr: pending (local ",
        ),
        (
            "pr-offline",
            "trackers: github\n",
            true,
            "down",
            "pr: pending (local ",
        ),
        // Nothing is carried to a tracker, so nothing waits.
        ("pr-no-tracker", "", true, "up", "pr: local ("),
    ];
    for (name, config, remote_there, mode, expected) in cases {
        let dir = project(name, config, remote_there, "pending").unwrap();
        work(&dir).unwrap();
        let (code, text) = devflow(&dir, mode, &["task", "finish"]).unwrap();
        assert_eq!(code, Some(0), "{name}: {text}");
        let line = pr_line(&dir);
        assert!(line.contains(expected), "{name}: {line}");
        assert!(
            !calls(&dir).contains("pr|create"),
            "{name}: {}",
            calls(&dir)
        );
        assert!(
            !calls(&dir).contains("issue|close"),
            "{name}: {}",
            calls(&dir)
        );
        // The squash commit is on the branch of the epic, made here.
        let subject = dir
            .git_answer(&["log", "-1", "--format=%s", "HEAD~1"])
            .unwrap();
        assert_eq!(subject, "E02-T01: card", "{name}");
    }
}

#[test]
fn e06_t04_c4_a_step_that_fails_changes_nothing_here_and_is_not_repeated() {
    for (mode, done, reason) in [
        (
            "nocreate",
            "On GitHub: epic/E02-payment is pushed, feature/E02-T01-card is pushed.",
            "the pull request could not be opened (boom: no pull request)",
        ),
        (
            "nomerge",
            "pull request #1 is opened.",
            "pull request #1 could not be merged (boom: no merge)",
        ),
    ] {
        let dir = project(
            &format!("pr-fails-{mode}"),
            "trackers: github\n",
            true,
            "github#9",
        )
        .unwrap();
        work(&dir).unwrap();
        let before = state(&dir).unwrap();
        let (code, text) = devflow(&dir, mode, &["task", "finish"]).unwrap();
        assert_eq!(code, Some(1), "{mode}: {text}");
        assert!(text.contains("nothing was merged here:"), "{mode}: {text}");
        assert!(text.contains(reason), "{mode}: {text}");
        assert!(text.contains(done), "{mode}: {text}");
        assert!(
            text.contains("run `devflow task finish` again"),
            "{mode}: {text}"
        );
        assert_eq!(state(&dir).unwrap(), before, "{mode}");

        // Corrected, the same command goes on; the pull request is not opened twice.
        let (code, text) = devflow(&dir, "up", &["task", "finish"]).unwrap();
        assert_eq!(code, Some(0), "{mode}: {text}");
        let opened = calls(&dir).matches("pr|create").count();
        assert_eq!(
            opened,
            if mode == "nocreate" { 2 } else { 1 },
            "{mode}: {}",
            calls(&dir)
        );
        assert!(
            pr_line(&dir).contains("pr: #1 ("),
            "{mode}: {}",
            pr_line(&dir)
        );
    }
}

#[test]
fn e06_t04_c4_an_issue_that_cannot_be_closed_does_not_undo_the_merge() {
    let dir = project("pr-no-close", "trackers: github\n", true, "github#9").unwrap();
    work(&dir).unwrap();
    let (code, text) = devflow(&dir, "noclose", &["task", "finish"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Its issue github#9 could not be closed (boom: no close)."),
        "{text}"
    );
    assert!(pr_line(&dir).contains("pr: #1 ("), "{}", pr_line(&dir));
}

#[test]
fn e06_t04_c5_a_task_is_walked_from_its_start_to_its_merged_pull_request() {
    // The proof is the one that a verified task has.
    let dir = project("pr-walk", "trackers: github\n", true, "").unwrap();
    work(&dir).unwrap();
    let tasks = fs::read_to_string(dir.path().join(FILE)).unwrap();
    assert!(tasks.contains("issue: github#1 |"), "{tasks}");
    assert!(dir.path().join(PROOF).exists());
    let (code, text) = devflow(&dir, "up", &["task", "finish"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = devflow(&dir, "up", &["task", "clean"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = devflow(&dir, "up", &["task", "next"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("devflow task start E02-T02"), "{text}");
    let log = calls(&dir);
    for step in [
        "issue|create|",
        "pr|create|",
        "pr|merge|1|",
        "issue|close|1|",
    ] {
        assert!(log.contains(step), "{step}: {log}");
    }
    assert!(
        pr_line(&dir).contains("issue: github#1 | branch: feature/E02-T01-card | pr: #1 ("),
        "{}",
        pr_line(&dir)
    );
}
