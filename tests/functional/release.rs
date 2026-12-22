//! `devflow release check` and `devflow release start`.

use std::fs;
use std::io;
use std::process::Output;

use crate::epic_start::project;
use crate::repository::TempDir;

const READY: &str = "\
# Plan
Status: accepted (2026-12-21)
## Release 0.1.0: first
Must have:
- a card can be saved
### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest
## Release 0.2.0: second
Must have:
- a card can be paid
### E02 payment
status: completed | depends: E01
Goal: It pays.
Out of scope: refunds
";

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

fn release(dir: &TempDir, words: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args = [&["release"], words].concat();
    Ok(said(&dir.devflow_with_name(dir.path(), &args)?))
}

const EPIC: &str = "# E02 payment\n\n## Epic criteria\n\n- A card is paid.\n- A card is refused when it is not valid.\n\n## Decisions\n";

fn tagged(name: &str, plan: &str) -> io::Result<TempDir> {
    let dir = project(name, plan)?;
    fs::create_dir_all(dir.path().join("docs/plan/E02-payment"))?;
    fs::write(dir.path().join("docs/plan/E02-payment/epic.md"), EPIC)?;
    dir.commit_all()?;
    dir.git(&["tag", "v0.1.0"])?;
    Ok(dir)
}

#[test]
fn e09_t01_c1_check_names_the_epics_that_are_not_closed_and_prints_the_must_have_list() {
    let plan = READY.replace(
        "status: completed | depends: E01",
        "status: planned | depends: E01",
    );
    let dir = tagged("release-check-open", &plan).unwrap();
    let (code, text) = release(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("Release 0.2.0"), "{text}");
    assert!(text.contains("Not ready: E02 payment (planned)"), "{text}");
    assert!(text.contains("- a card can be paid"), "{text}");
}

#[test]
fn e09_t01_c1_check_passes_when_every_epic_is_closed_and_a_version_can_be_named() {
    let dir = tagged("release-check-ready", READY).unwrap();
    let (code, text) = release(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Every epic is completed"), "{text}");
    // The first release of the plan has its tag already.
    let (code, text) = release(&dir, &["check", "0.1.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = release(&dir, &["check", "9.9.9"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("has no release 9.9.9"), "{text}");
}

#[test]
fn e09_t01_c1_a_release_with_an_empty_must_have_list_is_refused() {
    let plan = READY.replace("- a card can be paid\n", "");
    let dir = tagged("release-check-empty", &plan).unwrap();
    let (code, text) = release(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("must-have list is empty"), "{text}");
}

#[test]
fn e09_t01_c2_start_cuts_the_release_branch_from_develop() {
    let dir = tagged("release-start", READY).unwrap();
    let develop = dir.git_answer(&["rev-parse", "develop"]).unwrap();
    let (code, text) = release(&dir, &["start", "0.2.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"]).unwrap(),
        "release/0.2.0"
    );
    // One commit on top of develop: the notes.
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD~1"]).unwrap(), develop);
    assert!(text.contains("docs/releases/0.2.0.md"), "{text}");
    // The branch exists already.
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let (code, text) = release(&dir, &["start", "0.2.0"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("exists already"), "{text}");
}

#[test]
fn e09_t01_c2_start_refuses_a_bad_version_and_a_release_that_is_not_ready() {
    let dir = tagged("release-start-refused", READY).unwrap();
    for (version, why) in [
        ("0.1.0", "not higher than the last release"),
        ("0.0.9", "not higher than the last release"),
        ("1.2", "not a version"),
        ("v1.2.0", "not a version"),
        ("3.0.0", "has no release 3.0.0"),
    ] {
        let (code, text) = release(&dir, &["start", version]).unwrap();
        assert_ne!(code, Some(0), "{version}: {text}");
        assert!(text.contains(why), "{version}: {text}");
    }
    let plan = READY.replace(
        "status: completed | depends: E01",
        "status: in_progress | depends: E01",
    );
    let dir = tagged("release-start-notready", &plan).unwrap();
    let (code, text) = release(&dir, &["start", "0.2.0"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("the release is not ready"), "{text}");
    let branches = dir.git_answer(&["branch", "--list", "release/*"]).unwrap();
    assert!(branches.is_empty(), "{branches}");
}

#[test]
fn e09_t02_c1_start_commits_the_notes_made_from_the_closed_epics() {
    let dir = tagged("release-notes", READY).unwrap();
    let (code, text) = release(&dir, &["start", "0.2.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let notes = fs::read_to_string(dir.path().join("docs/releases/0.2.0.md")).unwrap();
    assert!(notes.starts_with("# Release 0.2.0: second\n"), "{notes}");
    assert!(notes.contains("## E02 payment\n\nIt pays.\n"), "{notes}");
    assert!(
        notes.contains("- A card is paid.\n- A card is refused when it is not valid.\n"),
        "{notes}"
    );
    assert!(
        !notes.contains("E01"),
        "an epic of another release is in the notes: {notes}"
    );
    let message = dir.git_answer(&["log", "-1", "--format=%s"]).unwrap();
    assert_eq!(message, "Release 0.2.0: Write the release notes");
    assert!(dir.git_answer(&["status", "--short"]).unwrap().is_empty());
}

#[test]
fn e09_t02_c2_a_release_branch_refuses_a_commit_that_devflow_did_not_write() {
    use crate::hook_branches::{assert_stopped, git, project};
    let dir = project("release-hook").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "release/1.0.0"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    fs::write(dir.path().join("code.txt"), "x").unwrap();
    dir.git(&["add", "code.txt"]).unwrap();
    let output = git(&dir, &["commit", "--quiet", "--message=change"]).unwrap();
    assert_stopped(&dir, &output, "takes no commit of your own", &head).unwrap();
}
