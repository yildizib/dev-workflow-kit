//! `devflow release check` and `devflow release start`.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Output;

use crate::epic_start::project;
use crate::fix::with_raise_setting;
use crate::hook_branches::{git, project_with};
use crate::repository::{TempDir, install_a_package};
use crate::task_pull_request::{GH, calls, remote};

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

const TAG: &str = "AI-Anthropic-claude-opus-5-5";

/// Like `tagged`, with the git hooks switched on.
fn hooked(name: &str, epic: &str) -> io::Result<TempDir> {
    let dir = project_with(name, ["test -d ."; 4])?;
    fs::write(dir.path().join("docs/plan/plan.md"), READY)?;
    fs::create_dir_all(dir.path().join("docs/plan/E02-payment"))?;
    fs::write(dir.path().join("docs/plan/E02-payment/epic.md"), epic)?;
    dir.commit_all()?;
    dir.git(&["tag", "v0.1.0"])?;
    Ok(dir)
}

/// `release start 0.2.0` as an agent runs it.
fn start_as_agent(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    let mut command = dir.devflow_command(&["release", "start", "0.2.0", TAG]);
    Ok(said(
        &command.env("CLAUDE_CODE_CHILD_SESSION", "1").output()?,
    ))
}

/// Nothing is left of a release that was not cut.
fn assert_not_cut(dir: &TempDir) -> io::Result<()> {
    let branch = dir.git_answer(&["branch", "--show-current"])?;
    assert_eq!(branch, "develop");
    assert_eq!(dir.git_answer(&["branch", "--list", "release/*"])?, "");
    assert_eq!(dir.git_answer(&["status", "--short"])?, "");
    Ok(())
}

#[test]
fn e25_t02_c1_an_agent_cuts_a_release_without_a_secret_review() -> io::Result<()> {
    let dir = hooked("release-start-agent", EPIC)?;
    let develop = dir.git_answer(&["rev-parse", "develop"])?;
    let (code, text) = start_as_agent(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let branch = dir.git_answer(&["branch", "--show-current"])?;
    assert_eq!(branch, "release/0.2.0");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD~1"])?, develop);
    let message = dir.git_answer(&["log", "-1", "--format=%B"])?;
    let expected = format!("Release 0.2.0: Write the release notes\n\n{TAG}");
    assert_eq!(message, expected);
    let files = dir.git_answer(&["show", "--name-only", "--format="])?;
    assert_eq!(files, "docs/releases/0.2.0.md");
    Ok(())
}

#[test]
fn e25_t02_c2_a_secret_in_the_notes_stops_the_release_and_leaves_nothing() -> io::Result<()> {
    let epic = EPIC.replace("A card is paid.", &format!("Paid with {}.", TOKEN.concat()));
    let dir = hooked("release-start-secret", &epic)?;
    for by_agent in [true, false] {
        let (code, text) = if by_agent {
            start_as_agent(&dir)?
        } else {
            release(&dir, &["start", "0.2.0"])?
        };
        assert_eq!(code, Some(2), "{by_agent}: {text}");
        assert!(text.contains("docs/releases/0.2.0.md"), "{text}");
        assert!(!text.contains("nobody has read"), "{text}");
        assert_not_cut(&dir)?;
        assert!(!dir.path().join("docs/releases/0.2.0.md").exists());
    }
    Ok(())
}

#[test]
fn e25_t02_c3_another_commit_of_an_agent_still_needs_the_review() -> io::Result<()> {
    let dir = hooked("release-start-other", EPIC)?;
    let (code, text) = start_as_agent(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    dir.git(&["checkout", "--quiet", "-b", "docs/idea", "develop"])?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    fs::write(dir.path().join("docs/idea.md"), "An idea\n")?;
    dir.git(&["add", "docs/idea.md"])?;
    let mut commit = dir.command("git", dir.path());
    let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let message = format!("docs: Add the idea\n\n{TAG}");
    commit
        .args(name)
        .args(["commit", "--quiet", "-m", &message]);
    let (code, text) = said(&commit.env("CLAUDE_CODE_CHILD_SESSION", "1").output()?);
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("nobody has read these staged changes"),
        "{text}"
    );
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"])?, head);
    Ok(())
}

#[test]
fn e25_t02_c4_notes_that_are_there_already_stop_before_the_branch() -> io::Result<()> {
    let dir = tagged("release-start-notes", READY)?;
    let notes = dir.path().join("docs/releases/0.2.0.md");
    fs::create_dir_all(dir.path().join("docs/releases"))?;
    fs::write(&notes, "# My notes\n")?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(1), "{text}");
    for part in [
        "docs/releases/0.2.0.md is in develop already",
        "devflow writes this file",
        "`git mv docs/releases/0.2.0.md <other name>`",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert_not_cut(&dir)?;
    assert_eq!(fs::read_to_string(&notes)?, "# My notes\n");
    Ok(())
}

const CHECKS: [&str; 12] = [
    "format",
    "lint",
    "unused_imports",
    "compile",
    "build",
    "tests",
    "architecture",
    "functional",
    "screen",
    "end_to_end",
    "coverage",
    "dependency_scan",
];

/// In two parts, so that this file holds no secret itself.
const TOKEN: [&str; 2] = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"];

/// A project on a release branch, in which every check has this command, except the ones named.
fn on_release(name: &str, command: &str, except: &[(&str, &str)]) -> io::Result<TempDir> {
    let dir = project_with(name, ["test -d ."; 4])?;
    let config = dir.path().join(".devflow/config.yml");
    let mut text = fs::read_to_string(&config)?;
    for check in CHECKS {
        let command = except
            .iter()
            .find(|(name, _)| *name == check)
            .map_or(command, |(_, command)| *command);
        let old = format!("\n  {check}: test -d .\n");
        let old = if text.contains(&old) {
            old
        } else {
            format!("\n  {check}:\n")
        };
        text = text.replace(&old, &format!("\n  {check}: {command}\n"));
    }
    fs::write(config, text)?;
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "-b", "release/1.0.0"])?;
    Ok(dir)
}

fn proof(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/devflow/release/1.0.0.md")).unwrap_or_default()
}

#[test]
fn e09_t03_c1_verify_runs_every_check_on_the_release_branch_and_writes_a_proof_for_its_code() {
    let dir = on_release("release-verify", "test -d .", &[]).unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Release 1.0.0 is verified"), "{text}");
    let proof = proof(&dir);
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert!(proof.contains("Fingerprint: "), "{proof}");
    assert!(proof.contains("Result: verified"), "{proof}");
    for check in CHECKS {
        assert!(
            proof.contains(&format!("- {check}: passed")),
            "{check}: {proof}"
        );
    }
    assert!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap() == head);
    // The proof is no commit of the release branch.
    assert!(dir.git_answer(&["status", "--short"]).unwrap().is_empty());
}

#[test]
fn e09_t03_c1_verify_is_for_a_release_branch_and_for_committed_code() {
    let dir = on_release("release-verify-place", "test -d .", &[]).unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("not a release branch"), "{text}");
    dir.git(&["checkout", "--quiet", "release/1.0.0"]).unwrap();
    fs::write(dir.path().join("code.rs"), "fn main() {}\n").unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("changes that are not committed"), "{text}");
}

#[test]
fn e09_t03_c2_the_secret_scan_reads_the_whole_history_also_a_secret_taken_out_later() {
    let dir = on_release("release-verify-secret", "test -d .", &[]).unwrap();
    fs::write(
        dir.path().join("old.txt"),
        format!("key {}\n", TOKEN.concat()),
    )
    .unwrap();
    dir.git(&["add", "old.txt"]).unwrap();
    let hooks = "core.hooksPath=/dev/null";
    git(&dir, &["-c", hooks, "commit", "--quiet", "--message=old"]).unwrap();
    dir.git(&["rm", "--quiet", "old.txt"]).unwrap();
    git(&dir, &["-c", hooks, "commit", "--quiet", "--message=gone"]).unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("old.txt"), "{text}");
    assert!(!text.contains("k2Jd"), "{text}");
    assert!(proof(&dir).contains("history secret scan: found secrets"));
}

#[test]
fn e09_t03_c3_a_failed_check_names_itself_and_the_proof_says_the_qa_is_not_green() {
    let dir = on_release(
        "release-verify-red",
        "test -d .",
        &[("lint", "false"), ("tests", "test -d .")],
    )
    .unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("is not verified"), "{text}");
    let proof = proof(&dir);
    assert!(proof.contains("- lint: failed"), "{proof}");
    assert!(proof.contains("- tests: not run"), "{proof}");
    assert!(proof.contains("Result: not verified"), "{proof}");
    assert!(!proof.contains("Result: verified"), "{proof}");
}

const PACKAGE: &str = "\npackage:\n  name: tool\n  files: out/tool\n  macos_arm64: mkdir -p out && echo mac > out/tool\n  linux_x64: mkdir -p out && echo linux > out/tool\n";

fn with_package(name: &str, package: &str) -> io::Result<TempDir> {
    let dir = project_with(name, ["test -d ."; 4])?;
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    fs::write(&config, format!("{text}{package}"))?;
    fs::create_dir_all(dir.path().join("src"))?;
    fs::write(dir.path().join("src/code.rs"), "fn main() {}\n")?;
    dir.commit_all()?;
    Ok(dir)
}

/// Brings the one "package" of the project, `installed.txt`, and writes down for which copy.
const SETUP: &str = "\
cp wanted.txt installed.txt || exit 1
basename \"$PWD\" >> \"$(git rev-parse --git-common-dir)/setup.log\"
";

/// Gives the project of the checked-out branch a `setup:`, without which `lint` is red.
pub fn with_setup(dir: &TempDir) -> io::Result<()> {
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    let text = text
        .replace("\nsetup:\n", "\nsetup: sh setup.sh\n")
        .replace(
            "\n  lint: test -d .\n",
            "\n  lint: cmp wanted.txt installed.txt\n",
        );
    assert!(
        text.contains("sh setup.sh") && text.contains("cmp"),
        "{text}"
    );
    fs::write(&config, text)?;
    fs::write(dir.path().join("setup.sh"), SETUP)?;
    fs::write(dir.path().join("wanted.txt"), "one\n")?;
    // The developer has the package in the working copy, which no commit carries.
    fs::write(dir.path().join("installed.txt"), "one\n")?;
    let ignore = dir.path().join(".gitignore");
    let text = fs::read_to_string(&ignore)?;
    fs::write(&ignore, format!("{text}/installed.txt\n"))?;
    dir.commit_all()
}

/// The copies in which `setup:` ran since the last call, in their order.
pub fn set_up(dir: &TempDir) -> io::Result<Vec<String>> {
    let log = dir.path().join(".git/setup.log");
    let text = fs::read_to_string(&log).unwrap_or_default();
    fs::write(&log, "")?;
    Ok(text.lines().map(str::to_owned).collect())
}

#[test]
fn e25_t03_c1_release_verify_runs_the_setup_every_time() -> io::Result<()> {
    let dir = on_release("release-setup", "test -d .", &[])?;
    with_setup(&dir)?;
    // The copy is new, then the same, and then it wants another package.
    for wanted in ["one\n", "one\n", "two\n"] {
        if fs::read_to_string(dir.path().join("wanted.txt"))? != wanted {
            fs::write(dir.path().join("wanted.txt"), wanted)?;
            dir.commit_all()?;
        }
        let (code, text) = release(&dir, &["verify"])?;
        assert_eq!(code, Some(0), "{wanted}: {text}");
        assert_eq!(set_up(&dir)?, ["release"], "{text}");
        assert!(proof(&dir).contains("- setup: passed"), "{}", proof(&dir));
    }
    dir.git(&["rm", "--quiet", "wanted.txt"])?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(1), "{text}");
    let proof = proof(&dir);
    assert!(proof.contains("- setup: failed"), "{proof}");
    assert!(
        proof.contains("Result: not verified: setup failed\n"),
        "{proof}"
    );
    Ok(())
}

#[test]
fn e27_t05_c4_release_verify_gives_the_coverage_command_what_changed_since_the_last_release()
-> io::Result<()> {
    let keep = "printf '%s\\n' {changed_files} > \"$(git rev-parse --git-common-dir)/words\"";
    let dir = on_release("release-coverage", "test -d .", &[("coverage", keep)])?;
    let words = || fs::read_to_string(dir.path().join(".git/words"));
    fs::write(dir.path().join("old.txt"), "x")?;
    dir.commit_all()?;
    // Without a release before it, every file of the code is named.
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let all = words()?;
    for file in ["old.txt", ".devflow/config.yml"] {
        assert!(all.lines().any(|line| line == file), "{file}: {all}");
    }
    dir.git(&["tag", "v0.1.0"])?;
    fs::write(dir.path().join("new.txt"), "x")?;
    // A file that is gone is not named.
    fs::remove_file(dir.path().join("old.txt"))?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(words()?, "new.txt\n");
    Ok(())
}

#[test]
fn e25_t03_c3_packages_and_the_merge_of_a_release_are_set_up_first() -> io::Result<()> {
    let package = PACKAGE.replace("mkdir", "cmp wanted.txt installed.txt && mkdir");
    let dir = shippable("ship-setup", &[], &package)?;
    with_setup(&dir)?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    set_up(&dir)?;
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    let targets = ["linux_x64", "macos_arm64"];
    let copies =
        ["preflight", "package"].map(|kind| targets.map(|target| format!("{kind}-1.0.0-{target}")));
    assert_eq!(set_up(&dir)?, copies.concat(), "{text}");
    let (code, text) = finish(&dir, "up")?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(set_up(&dir)?, ["release-finish"], "{text}");
    Ok(())
}

#[test]
fn e25_t03_c3_a_setup_that_fails_builds_no_package() -> io::Result<()> {
    let dir = with_package("package-no-setup", PACKAGE)?;
    with_setup(&dir)?;
    dir.git(&["rm", "--quiet", "wanted.txt"])?;
    dir.commit_all()?;
    dir.git(&["tag", "v1.0.0"])?;
    let (code, text) = release(&dir, &["package", "1.0.0"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the setup command failed"), "{text}");
    let made = dir.path().join(".git/devflow/release/1.0.0");
    assert!(!made.join("tool-1.0.0-macos_arm64.tar.gz").exists());
    Ok(())
}

/// The step of the workflow that builds, run as the host runs it: with `sh` in a checkout.
#[test]
fn e25_t03_c4_the_workflow_runs_the_setup_before_the_build() -> io::Result<()> {
    let own = include_str!("../../.github/workflows/release.yml");
    assert_eq!(own, include_str!("../../src/adapters/github/release.yml"));
    let step = own.split("- name: Build the package").nth(1);
    let step = step.and_then(|text| text.split("run: |\n").nth(1));
    let step = step.unwrap_or_default();
    let lines = step
        .lines()
        .take_while(|line| line.starts_with("          "));
    let script: String = lines.map(|line| format!("{}\n", line.trim())).collect();
    assert!(script.contains("tar czf"), "{script}");
    let package = PACKAGE.replace("mkdir", "cmp wanted.txt installed.txt && mkdir");
    let dir = with_package("workflow-setup", &package)?;
    let build = || {
        let mut shell = dir.command("sh", dir.path());
        shell.args(["-c", &script]).env("GITHUB_ENV", "/dev/null");
        shell
            .env("TAG", "v1.0.0")
            .env("TARGET", "linux_x64")
            .output()
    };
    // Without a `setup:` there is nothing to run, and this build misses its package.
    let (code, text) = said(&build()?);
    assert_ne!(code, Some(0), "{text}");
    with_setup(&dir)?;
    let (code, text) = said(&build()?);
    assert_eq!(code, Some(0), "{text}");
    assert!(dir.path().join("tool-1.0.0-linux_x64.tar.gz").is_file());
    // A setup that fails stops the build.
    fs::remove_file(dir.path().join("wanted.txt"))?;
    fs::write(dir.path().join("out/tool"), "old")?;
    let (code, text) = said(&build()?);
    assert_ne!(code, Some(0), "{text}");
    Ok(())
}

fn setup_check(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    Ok(said(
        &dir.devflow_with_name(dir.path(), &["setup", "check"])?,
    ))
}

#[test]
fn e09_t04_c1_setup_check_reports_a_package_description_that_is_missing_or_not_understood() {
    let dir = with_package("package-setup", PACKAGE).unwrap();
    let (_, text) = setup_check(&dir).unwrap();
    assert!(
        text.contains("package") && !text.contains("not described"),
        "{text}"
    );

    let dir = with_package("package-gaps", "\npackage:\n  name: tool\n").unwrap();
    let (code, text) = setup_check(&dir).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("not described: files"), "{text}");
    assert!(text.contains("not described: a target"), "{text}");

    let dir = with_package("package-wrong", "\npackage:\n  windows: make\n").unwrap();
    let (code, text) = setup_check(&dir).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("unknown key 'windows'"), "{text}");
}

#[test]
fn e09_t04_c2_a_package_is_built_from_the_tag_with_only_the_compiled_files_and_a_checksum() {
    let dir = with_package("package-build", PACKAGE).unwrap();
    let (code, text) = release(&dir, &["package", "1.0.0"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("no tag v1.0.0"), "{text}");

    dir.git(&["tag", "v1.0.0"]).unwrap();
    // What is not committed is not in the package.
    fs::write(dir.path().join("src/late.rs"), "late\n").unwrap();
    let (code, text) = release(&dir, &["package", "1.0.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let made = dir.path().join(".git/devflow/release/1.0.0");
    for target in ["macos_arm64", "linux_x64"] {
        let name = format!("tool-1.0.0-{target}.tar.gz");
        assert!(made.join(&name).is_file(), "{text}");
        let sum = fs::read_to_string(made.join(format!("{name}.sha256"))).unwrap();
        assert!(sum.trim_end().ends_with(&format!("  {name}")), "{sum}");
        assert_eq!(sum.split_whitespace().next().unwrap().len(), 64, "{sum}");
        let listing = dir
            .command("tar", dir.path())
            .args(["-tzf"])
            .arg(made.join(&name))
            .output()
            .unwrap();
        let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
        assert_eq!(listing.trim(), "out/tool", "{listing}");
    }
    assert!(
        dir.git_answer(&["status", "--short"])
            .unwrap()
            .replace("?? src/late.rs", "")
            .trim()
            .is_empty()
    );
}

#[test]
fn e09_t04_c2_a_build_that_fails_or_leaves_no_file_is_no_package() {
    let broken = PACKAGE.replace("echo mac > out/tool", "false");
    let dir = with_package("package-failed", &broken).unwrap();
    dir.git(&["tag", "v1.0.0"]).unwrap();
    let (code, text) = release(&dir, &["package", "1.0.0"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("build failed"), "{text}");
    let made = dir.path().join(".git/devflow/release/1.0.0");
    assert!(!made.join("tool-1.0.0-macos_arm64.tar.gz").exists());
}

/// A release branch that is verified, with a remote, the stand-in `gh` and its notes.
pub fn shippable(name: &str, except: &[(&str, &str)], extra: &str) -> io::Result<TempDir> {
    let dir = on_release(name, "test -d .", except)?;
    // Its merge makes a merge commit, and its pull requests are told apart by their base.
    let gh = GH
        .replace("-p \"$parent\" -F -", "-p \"$parent\" -p \"$sha\" -F -")
        .replace("shift 2; head=\n", "shift 2; head=; base=\n")
        .replace(
            "[ \"$1\" = --head ] && { head=$2; shift; }; shift; done",
            "[ \"$1\" = --head ] && { head=$2; shift; }; [ \"$1\" = --base ] && { base=$2; shift; }; shift; done",
        )
        .replace("pr-$(key \"$head\")\"", "pr-$(key \"$head\")-$(key \"$base\")\"");
    dir.script("bin/gh", &gh)?;
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address])?;
    dir.git(&["remote", "add", "origin", &address])?;
    dir.git(&["push", "--quiet", "origin", "main", "develop"])?;
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    let text = text.replace("\ntrackers:\n", "\ntrackers: github\n");
    fs::write(&config, format!("{text}{extra}"))?;
    let ignore = dir.path().join(".gitignore");
    let text = fs::read_to_string(&ignore).unwrap_or_default();
    fs::write(&ignore, format!("{text}/bin/\n/remote.git/\n"))?;
    fs::create_dir_all(dir.path().join("docs/releases"))?;
    fs::write(
        dir.path().join("docs/releases/1.0.0.md"),
        "# Release 1.0.0: first\n",
    )?;
    dir.git(&["add", "-A"])?;
    let hooks = "core.hooksPath=/dev/null";
    git(&dir, &["-c", hooks, "commit", "--quiet", "--message=notes"])?;
    Ok(dir)
}

fn ship(dir: &TempDir, typed: &str) -> io::Result<(Option<i32>, String)> {
    let env = gh_env(dir);
    Ok(said(&dir.devflow_in_terminal_with(
        &["release", "ship"],
        typed,
        &env,
    )?))
}

/// The environment that makes the stand-in `gh` work in `dir`.
pub fn gh_env(dir: &TempDir) -> [(&'static str, String); 5] {
    let bin = dir.path().join("bin");
    [
        ("PATH", format!("{}:/usr/bin:/bin", bin.display())),
        (
            "GH_LOG",
            dir.path().join(".git/gh.log").display().to_string(),
        ),
        (
            "GH_STATE",
            dir.path().join(".git/gh-state").display().to_string(),
        ),
        (
            "GH_REMOTE",
            dir.path().join("remote.git").display().to_string(),
        ),
        ("GH_MODE", "up".to_owned()),
    ]
}

#[test]
fn e09_t05_c1_ship_needs_a_green_qa_for_this_code_and_the_yes_of_the_developer() {
    let dir = shippable("ship-gate", &[], "").unwrap();
    let (code, text) = ship(&dir, "yes\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("there is no full QA"), "{text}");

    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    // An agent, or a command with no terminal, is refused.
    let (code, text) = release(&dir, &["ship"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("only the developer ships"), "{text}");

    // Other code than the one that was checked.
    fs::write(dir.path().join("late.txt"), "late\n").unwrap();
    dir.git(&["add", "-A"]).unwrap();
    git(
        &dir,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--quiet",
            "--message=late",
        ],
    )
    .unwrap();
    let (code, text) = ship(&dir, "yes\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("for other code"), "{text}");

    assert_eq!(release(&dir, &["verify"]).unwrap().0, Some(0));
    let (code, text) = ship(&dir, "no\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("the answer was not yes"), "{text}");
    assert!(!calls(&dir).contains("pr|create"), "{}", calls(&dir));
}

#[test]
fn e09_t05_c1_a_red_qa_does_not_ship() {
    let dir = shippable("ship-red", &[("lint", "false")], "").unwrap();
    assert_eq!(release(&dir, &["verify"]).unwrap().0, Some(1));
    let (code, text) = ship(&dir, "yes\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("is not green"), "{text}");
    assert!(!calls(&dir).contains("pr|create"));
}

#[test]
fn e09_t05_c2_ship_merges_by_pull_request_tags_the_merge_and_publishes_with_the_packages() {
    let dir = shippable("ship-all", &[], PACKAGE).unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = ship(&dir, "yes\nhere\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(
        log.contains("pr|create|--base|main|--head|release/1.0.0|--title|Release 1.0.0|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|1|--merge|--match-head-commit|"),
        "{log}"
    );
    assert!(log.contains("release|create|v1.0.0|--verify-tag|"), "{log}");
    assert!(log.contains("tool-1.0.0-macos_arm64.tar.gz"), "{log}");
    assert!(log.contains("tool-1.0.0-linux_x64.tar.gz.sha256"), "{log}");
    let merge = remote(&dir, &["rev-parse", "refs/heads/main"]).unwrap();
    assert_eq!(
        remote(&dir, &["rev-parse", "refs/tags/v1.0.0^{commit}"]).unwrap(),
        merge
    );
    let parents = remote(&dir, &["log", "-1", "--format=%P", &merge]).unwrap();
    assert_eq!(parents.split_whitespace().count(), 2, "{parents}");
    assert_eq!(dir.git_answer(&["rev-parse", "main"]).unwrap(), merge);
    // The release branch stays until `release finish`.
    assert!(
        dir.git_answer(&["branch", "--list", "release/1.0.0"])
            .unwrap()
            .contains("release/1.0.0")
    );
}

fn finish(dir: &TempDir, mode: &str) -> io::Result<(Option<i32>, String)> {
    crate::task_pull_request::devflow(dir, mode, &["release", "finish"])
}

/// A release that is shipped, on its branch.
fn shipped(name: &str) -> io::Result<TempDir> {
    let dir = shippable(name, &[], "")?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = ship(&dir, "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    Ok(dir)
}

fn branches(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["for-each-ref", "--format=%(refname:short)", "refs/heads"])
}

#[test]
fn e09_t06_c1_finish_merges_the_release_into_develop_after_the_checks_ran_on_the_result() {
    let dir = shippable("finish-unshipped", &[], "").unwrap();
    let (code, text) = finish(&dir, "up").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("is not shipped"), "{text}");

    let dir = shipped("finish-merge").unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (code, text) = finish(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("The checks of a task run on the result of the merge"),
        "{text}"
    );
    let log = calls(&dir);
    assert!(
        log.contains("pr|create|--base|develop|--head|release/1.0.0|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|2|--merge|--match-head-commit|"),
        "{log}"
    );
    let develop = remote(&dir, &["rev-parse", "refs/heads/develop"]).unwrap();
    let parents = remote(&dir, &["log", "-1", "--format=%P", &develop]).unwrap();
    assert_eq!(parents.split_whitespace().count(), 2, "{parents}");
    assert!(parents.contains(&head), "{parents}");
    assert_eq!(dir.git_answer(&["rev-parse", "develop"]).unwrap(), develop);
}

#[test]
fn e09_t06_c1_a_merge_that_fails_its_checks_opens_no_pull_request() {
    let dir = shipped("finish-red").unwrap();
    // The checkout takes the ignored script away, so it is written again.
    let gh = fs::read_to_string(dir.path().join("bin/gh")).unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config).unwrap();
    fs::write(
        &config,
        text.replace("\n  lint: test -d .\n", "\n  lint: false\n"),
    )
    .unwrap();
    dir.git(&["add", ".devflow/config.yml"]).unwrap();
    git(
        &dir,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--quiet",
            "--message=red",
        ],
    )
    .unwrap();
    dir.git(&["checkout", "--quiet", "release/1.0.0"]).unwrap();
    dir.script("bin/gh", &gh).unwrap();
    let (code, text) = finish(&dir, "up").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("does not pass its checks"), "{text}");
    assert!(text.contains("lint"), "{text}");
    assert!(!calls(&dir).contains("--base|develop"), "{}", calls(&dir));
    assert!(branches(&dir).unwrap().contains("release/1.0.0"));
}

#[test]
fn e09_t06_c2_the_branch_goes_only_after_the_merge_and_the_tag_stays() {
    let dir = shipped("finish-branch").unwrap();
    let (code, text) = finish(&dir, "nomerge").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("could not be merged"), "{text}");
    assert!(!text.contains("is finished"), "{text}");
    assert!(branches(&dir).unwrap().contains("release/1.0.0"));
    let on_remote = remote(&dir, &["for-each-ref", "--format=%(refname)", "refs/heads"]).unwrap();
    assert!(on_remote.contains("release/1.0.0"), "{on_remote}");

    let (code, text) = finish(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("is finished"), "{text}");
    assert!(!branches(&dir).unwrap().contains("release/"));
    let on_remote = remote(&dir, &["for-each-ref", "--format=%(refname)", "refs/heads"]).unwrap();
    assert!(!on_remote.contains("release/1.0.0"), "{on_remote}");
    assert_eq!(
        dir.git_answer(&["tag", "--list", "v1.0.0"]).unwrap(),
        "v1.0.0"
    );
    assert!(
        remote(&dir, &["tag", "--list", "v1.0.0"])
            .unwrap()
            .contains("v1.0.0")
    );
    assert_eq!(
        dir.git_answer(&["symbolic-ref", "--short", "HEAD"])
            .unwrap(),
        "develop"
    );
    assert_eq!(calls(&dir).matches("pr|create|--base|develop").count(), 1);
}

#[test]
fn e09_t08_c1_a_package_that_cannot_be_built_stops_ship_before_anything_outside() {
    let broken = PACKAGE.replace("echo linux > out/tool", "false");
    let dir = shippable("ship-preflight", &[], &broken).unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = ship(&dir, "yes\nhere\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("the package for linux_x64 cannot be built"),
        "{text}"
    );
    assert!(text.contains("Nothing was done on GitHub"), "{text}");
    assert_eq!(calls(&dir).matches("pr|").count(), 0, "{}", calls(&dir));
    let on_remote = remote(&dir, &["for-each-ref", "--format=%(refname)"]).unwrap();
    assert!(
        !on_remote.contains("release/1.0.0") && !on_remote.contains("tags/"),
        "{on_remote}"
    );
    assert_eq!(dir.git_answer(&["tag", "--list", "v1.0.0"]).unwrap(), "");
}

#[test]
fn e09_t08_c2_ship_sets_no_tag_when_the_merge_holds_other_content_than_the_release() {
    let dir = shippable("ship-content", &[], "").unwrap();
    let (code, text) = release(&dir, &["verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    // The stand-in merges the tree of the base, not of the release.
    let path = dir.path().join("bin/gh");
    let gh = fs::read_to_string(&path).unwrap();
    let other = gh.replace(
        "tree=$(git_remote rev-parse \"refs/heads/$head^{tree}\")",
        "tree=$(git_remote rev-parse \"refs/heads/$base^{tree}\")",
    );
    assert_ne!(gh, other);
    dir.script("bin/gh", &other).unwrap();
    let (code, text) = ship(&dir, "yes\n").unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("is not the content of release/1.0.0"),
        "{text}"
    );
    assert_eq!(dir.git_answer(&["tag", "--list", "v1.0.0"]).unwrap(), "");
    assert!(!calls(&dir).contains("release|create"));
    let tags = remote(&dir, &["tag", "--list"]).unwrap();
    assert!(tags.is_empty(), "{tags}");
}

/// The `package:` part of the configuration of devflow itself.
fn own_package() -> String {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.devflow/config.yml"))
        .unwrap_or_default();
    let from = text.find("package:").unwrap_or(text.len());
    format!("\n{}", &text[from..])
}

#[test]
fn e15_t01_c1_devflow_describes_its_own_package_for_both_platforms() {
    let package = own_package();
    assert!(package.contains("name: devflow"), "{package}");
    assert!(package.contains("files: devflow\n"), "{package}");
    for target in ["macos_arm64", "linux_x64"] {
        assert!(
            package.contains(&format!("{target}: sh scripts/build-package.sh {target}")),
            "{package}"
        );
    }
    let dir = with_package("own-package", &package).unwrap();
    let (_, text) = setup_check(&dir).unwrap();
    assert!(
        text.contains("package") && !text.contains("not described"),
        "{text}"
    );
    // The build script is there, and refuses a target that it does not know.
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/build-package.sh");
    let output = std::process::Command::new("sh")
        .args([script, "windows"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown target: windows"));
}

#[test]
fn e15_t01_c2_the_archive_of_a_package_holds_the_single_file_devflow_at_its_root() {
    let build = "mkdir -p target && echo program > devflow";
    let own = own_package();
    let package = own
        .lines()
        .map(|line| match line.trim_start().split_once(':') {
            Some((target @ ("macos_arm64" | "linux_x64"), _)) => format!("  {target}: {build}"),
            _ => line.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let dir = with_package("own-archive", &package).unwrap();
    dir.git(&["tag", "v1.0.0"]).unwrap();
    let (code, text) = release(&dir, &["package", "1.0.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let made = dir.path().join(".git/devflow/release/1.0.0");
    for target in ["macos_arm64", "linux_x64"] {
        let name = format!("devflow-1.0.0-{target}.tar.gz");
        let listing = std::process::Command::new("tar")
            .arg("-tzf")
            .arg(made.join(&name))
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&listing.stdout).trim(),
            "devflow",
            "{target}"
        );
        let sum = fs::read_to_string(made.join(format!("{name}.sha256"))).unwrap();
        assert!(sum.trim_end().ends_with(&name), "{sum}");
    }
}

/// The project reports `reported` through the setting `version`.
fn reporting(dir: &TempDir, reported: &str) -> io::Result<()> {
    fs::create_dir_all(dir.path().join(".devflow"))?;
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config).unwrap_or_default();
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with("version:"))
        .collect();
    fs::write(
        config,
        format!("{}\nversion: {reported}\n", kept.join("\n")),
    )?;
    dir.commit_all()
}

#[test]
fn e21_t01_c3_check_and_start_stop_when_develop_reports_another_version_and_cut_no_branch()
-> io::Result<()> {
    let dir = tagged("release-version-develop", READY)?;
    reporting(&dir, "echo 0.1.0")?;
    let (code, text) = release(&dir, &["check"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("0.1.0") && text.contains("0.2.0"), "{text}");
    assert!(text.contains("version"), "{text}");
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("reports version 0.1.0"), "{text}");
    assert!(
        !branches(&dir)?.contains("release/0.2.0"),
        "{}",
        branches(&dir)?
    );
    reporting(&dir, "echo 0.2.0")?;
    let (code, text) = release(&dir, &["check"])?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e21_t01_c3_verify_and_ship_stop_on_the_release_branch_before_anything_is_pushed()
-> io::Result<()> {
    let dir = on_release("release-version-branch", "test -d .", &[])?;
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    fs::write(&config, format!("{text}\nversion: echo 0.9.0\n"))?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("reports version 0.9.0"), "{text}");
    assert!(text.contains("1.0.0"), "{text}");
    assert!(proof(&dir).is_empty());
    Ok(())
}

#[test]
fn e21_t01_c5_without_the_setting_the_commands_go_on_and_say_nothing_was_compared() -> io::Result<()>
{
    let dir = tagged("release-version-none", READY)?;
    let (code, text) = release(&dir, &["check"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("was not checked"), "{text}");
    assert!(text.contains("version: <command>"), "{text}");
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("was not checked"), "{text}");
    Ok(())
}

#[test]
fn e21_t01_c2_a_version_command_that_fails_names_itself() -> io::Result<()> {
    let dir = tagged("release-version-fails", READY)?;
    reporting(&dir, "sh -c 'echo broken >&2; exit 3'")?;
    let (code, text) = release(&dir, &["check"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("broken"), "{text}");
    Ok(())
}

/// A project that keeps its version in `version.txt`, at 0.1.0, and raises it with `command`.
fn raising(name: &str, command: &str) -> io::Result<TempDir> {
    let dir = tagged(name, READY)?;
    let setting = format!("version: cat version.txt\nraise_version: {command}\n");
    with_raise_setting(&dir, &setting)?;
    Ok(dir)
}

#[test]
fn e26_t04_c2_start_raises_the_version_on_the_release_branch_in_a_commit_of_its_own()
-> io::Result<()> {
    // It changes a file, makes another one, and leaves one that is ignored.
    let command = "echo {version} > version.txt; echo {version} > made.txt; echo x > ignored.txt";
    let dir = raising("release-raise", command)?;
    let develop = dir.git_answer(&["rev-parse", "develop"])?;
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("raised to 0.2.0"), "{text}");
    assert!(text.contains("echo 0.2.0 > version.txt"), "{text}");
    assert!(
        text.contains("Next step: `devflow release verify`"),
        "{text}"
    );
    let subjects = dir.git_answer(&["log", "--format=%s", "develop..release/0.2.0"])?;
    assert_eq!(
        subjects.trim(),
        "Release 0.2.0: Raise the version\nRelease 0.2.0: Write the release notes"
    );
    let changed = dir.git_answer(&["diff", "--name-only", "HEAD~1", "HEAD"])?;
    assert_eq!(changed.trim(), "made.txt\nversion.txt");
    assert_eq!(
        dir.git_answer(&["show", "HEAD:version.txt"])?.trim(),
        "0.2.0"
    );
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?.trim(), "");
    assert_eq!(dir.git_answer(&["rev-parse", "develop"])?, develop);
    Ok(())
}

#[test]
fn e26_t04_c2_an_agent_gives_its_tag_to_both_commits() -> io::Result<()> {
    let dir = raising("release-raise-agent", "echo {version} > version.txt")?;
    let args = ["release", "start", "0.2.0", "AI-Vendor-model"];
    let output = dir.devflow_with_name(dir.path(), &args)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let bodies = dir.git_answer(&["log", "--format=%b", "develop..release/0.2.0"])?;
    assert_eq!(bodies.matches("AI-Vendor-model").count(), 2, "{bodies}");
    Ok(())
}

#[test]
fn e26_t04_c2_a_version_that_develop_has_already_is_not_raised_again() -> io::Result<()> {
    // Some tools fail when they are asked for the version that is there.
    let dir = raising("release-raise-there", "echo {version}; exit 1")?;
    fs::write(dir.path().join("version.txt"), "0.2.0\n")?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(0), "{text}");
    let subjects = dir.git_answer(&["log", "--format=%s", "develop..release/0.2.0"])?;
    assert_eq!(subjects.trim(), "Release 0.2.0: Write the release notes");
    Ok(())
}

#[test]
fn e26_t04_c3_a_command_that_fails_or_misses_the_number_leaves_nothing_behind() -> io::Result<()> {
    let writes = "echo {version} > version.txt; mkdir -p new; echo x > new/made.txt";
    let commits = "git -c user.name=T -c user.email=t@example.com commit --quiet --all -m own";
    for (name, command, said) in [
        ("fails", format!("{writes}; echo broken; exit 3"), "broken"),
        (
            "other",
            "echo 0.9.0 > version.txt; echo {version} > made.txt".to_owned(),
            "0.9.0",
        ),
        ("nothing", "echo {version}".to_owned(), "0.1.0"),
        ("commits", format!("{writes}; {commits}"), "commit"),
        (
            "leaves",
            format!("git checkout --quiet -b other; {writes}; {commits}"),
            "A new branch or tag stays",
        ),
        (
            "nests",
            format!("{writes}; git init --quiet inner; exit 3"),
            "failed",
        ),
    ] {
        let dir = raising(&format!("release-raise-{name}"), &command)?;
        let before = dir.git_answer(&["rev-parse", "HEAD"])?;
        let (code, text) = release(&dir, &["start", "0.2.0"])?;
        assert_ne!(code, Some(0), "{name}: {text}");
        assert!(text.contains(said), "{name}: {text}");
        assert!(text.contains("raise_version"), "{name}: {text}");
        assert!(!branches(&dir)?.contains("release/"), "{name}");
        let here = dir.git_answer(&["branch", "--show-current"])?;
        assert_eq!(here.trim(), "develop", "{name}");
        assert_eq!(dir.git_answer(&["rev-parse", "HEAD"])?, before, "{name}");
        let left = dir.git_answer(&["status", "--porcelain"])?;
        assert_eq!(left.trim(), "", "{name}");
        for made in ["new", "inner"] {
            assert!(!dir.path().join(made).exists(), "{name}: {made}");
        }
        let version = fs::read_to_string(dir.path().join("version.txt"))?;
        assert_eq!(version, "0.1.0\n", "{name}");
    }
    Ok(())
}

#[test]
fn e26_t04_c3_a_commit_that_a_hook_stops_is_named_with_its_reason() -> io::Result<()> {
    let dir = raising("release-raise-stopped", "echo {version} > version.txt")?;
    // The commit of the notes passes; the one of the version does not.
    let hook =
        "#!/bin/sh\ngit diff --cached --quiet -- version.txt || { echo no luck >&2; exit 1; }\n";
    dir.script(".git/hooks/pre-commit", hook)?;
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("no luck") && text.contains("raise_version"),
        "{text}"
    );
    assert!(!branches(&dir)?.contains("release/"), "{text}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?.trim(), "");
    Ok(())
}

#[test]
fn e26_t04_c2_a_command_that_changed_nothing_is_not_called_a_raise() -> io::Result<()> {
    let dir = raising("release-raise-idle", "true {version}")?;
    fs::write(
        dir.path().join(".devflow/config.yml"),
        "raise_version: true {version}\n",
    )?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["start", "0.2.0"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("changed nothing"), "{text}");
    assert!(text.contains("was not checked"), "{text}");
    assert!(!text.contains("is raised"), "{text}");
    Ok(())
}

#[test]
fn e26_t04_c4_check_does_not_ask_that_develop_has_the_number_when_start_raises_it() -> io::Result<()>
{
    let dir = raising("release-raise-check", "echo {version} > version.txt")?;
    let (code, text) = release(&dir, &["check"])?;
    assert_eq!(code, Some(0), "{text}");
    for part in ["0.1.0", "0.2.0", "`devflow release start 0.2.0` raises it"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    // Without the setting the number is asked for, by both commands.
    fs::write(
        dir.path().join(".devflow/config.yml"),
        "version: cat version.txt\n",
    )?;
    dir.commit_all()?;
    for words in [&["check"][..], &["start", "0.2.0"]] {
        let (code, text) = release(&dir, words)?;
        assert_ne!(code, Some(0), "{text}");
        assert!(text.contains("reports version 0.1.0"), "{text}");
    }
    Ok(())
}

/// The project reports what `docs/version.txt` holds, which no fingerprint counts as code.
const READS_VERSION: &str = "\nversion: cat docs/version.txt\n";

fn write_version(dir: &TempDir, version: &str) -> io::Result<()> {
    fs::write(dir.path().join("docs/version.txt"), format!("{version}\n"))?;
    dir.commit_all()
}

#[test]
fn e23_t04_c1_ship_refuses_a_wrong_version_before_the_host() -> io::Result<()> {
    let dir = shippable("ship-version", &[], READS_VERSION)?;
    write_version(&dir, "1.0.0")?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");

    // The version changes after the QA; the code, which the proof is bound to, does not.
    write_version(&dir, "0.9.0")?;
    let (code, text) = ship(&dir, "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("reports version 0.9.0"), "{text}");
    assert!(!text.contains("Ship release 1.0.0?"), "{text}");
    assert!(!calls(&dir).contains("pr|create"), "{}", calls(&dir));

    Ok(())
}

#[test]
fn e23_t04_c3_ship_with_the_right_version_asks_the_developer_and_an_agent_cannot_answer()
-> io::Result<()> {
    let dir = shippable("ship-question", &[], READS_VERSION)?;
    write_version(&dir, "1.0.0")?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = ship(&dir, "no\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("Ship release 1.0.0?"), "{text}");
    assert!(text.contains("the answer was not yes"), "{text}");
    assert!(!calls(&dir).contains("pr|create"), "{}", calls(&dir));

    // An agent has no terminal to answer in, and is stopped before the question.
    let (code, text) = release(&dir, &["ship"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("only the developer ships"), "{text}");
    assert!(!text.contains("Ship release 1.0.0?"), "{text}");
    Ok(())
}

/// The `package:` part, with a build for `linux_x64` that fails on its second run, which is the
/// build of the real packages: the first is the try before anything is pushed.
fn fails_the_second_time(counter: &str) -> String {
    let linux = format!(
        "n=$(cat {counter} 2>/dev/null || echo 0); n=$((n+1)); echo $n > {counter}; \
         [ $n -ne 2 ] && mkdir -p out && echo linux > out/tool"
    );
    PACKAGE.replace("mkdir -p out && echo linux > out/tool", &linux)
}

#[test]
fn e23_t05_c1_after_the_yes_ship_asks_where_the_packages_are_built() -> io::Result<()> {
    let dir = shippable("ship-where", &[], PACKAGE)?;
    assert_eq!(release(&dir, &["verify"])?.0, Some(0));
    let (code, text) = ship(&dir, "yes\nsomewhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Build the packages here or on GitHub?"),
        "{text}"
    );
    assert!(text.contains("Packages"), "{text}");

    // A project that ships no packages has nothing to ask.
    let dir = shippable("ship-where-none", &[], "")?;
    assert_eq!(release(&dir, &["verify"])?.0, Some(0));
    let (code, text) = ship(&dir, "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("Build the packages"), "{text}");
    Ok(())
}

#[test]
fn e23_t05_c2_a_package_that_fails_when_it_is_built_leaves_no_tag_on_the_remote() -> io::Result<()>
{
    let dir = shippable("ship-late-failure", &[], "")?;
    let counter = dir.path().join(".git/builds").display().to_string();
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    fs::write(
        &config,
        format!("{text}{}", fails_the_second_time(&counter)),
    )?;
    dir.commit_all()?;
    assert_eq!(release(&dir, &["verify"])?.0, Some(0));

    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("is merged"), "{text}");
    let tags = remote(&dir, &["tag", "--list"])?;
    assert!(tags.is_empty(), "{tags}");
    assert!(!calls(&dir).contains("release|create"), "{}", calls(&dir));

    // What is done is not repeated, and the next run builds and publishes.
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(remote(&dir, &["tag", "--list"])?.contains("v1.0.0"));
    assert_eq!(
        calls(&dir).matches("pr|create").count(),
        1,
        "{}",
        calls(&dir)
    );
    Ok(())
}

#[test]
fn e23_t05_c3_a_release_that_the_host_has_is_not_published_again() -> io::Result<()> {
    let dir = shippable("ship-has-release", &[], PACKAGE)?;
    assert_eq!(release(&dir, &["verify"])?.0, Some(0));
    let state = dir.path().join(".git/gh-state");
    fs::create_dir_all(&state)?;
    fs::write(
        state.join("release-v1.0.0"),
        "tool-1.0.0-macos_arm64.tar.gz\n",
    )?;
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("on the host already"), "{text}");
    let log = calls(&dir);
    assert!(log.contains("release|view|v1.0.0|"), "{log}");
    assert!(!log.contains("release|create"), "{log}");
    assert!(remote(&dir, &["tag", "--list"])?.contains("v1.0.0"));
    Ok(())
}

/// Both archives and both checksum files that the workflow of the host attaches.
const ASSETS: &str = "tool-1.0.0-macos_arm64.tar.gz tool-1.0.0-macos_arm64.tar.gz.sha256 \
                      tool-1.0.0-linux_x64.tar.gz tool-1.0.0-linux_x64.tar.gz.sha256";

/// `release ship` with the answers typed, the host as the place of the build, and what the
/// stand-in does as the workflow: `mode` for `GH_MODE`, `run` for how its run ends, `assets` for the
/// files that it attaches.
fn ship_on_the_host(
    dir: &TempDir,
    mode: &str,
    run: &str,
    assets: &str,
) -> io::Result<(Option<i32>, String)> {
    let mut env: Vec<(&str, String)> = gh_env(dir).into_iter().collect();
    env.retain(|(name, _)| *name != "GH_MODE");
    env.extend([
        ("GH_MODE", mode.to_owned()),
        ("GH_RUN", run.to_owned()),
        ("GH_ASSETS", assets.to_owned()),
        ("DEVFLOW_RUN_WAIT", "0".to_owned()),
    ]);
    Ok(said(&dir.devflow_in_terminal_with(
        &["release", "ship"],
        "yes\nhost\n",
        &env,
    )?))
}

pub fn on_the_host_project(name: &str) -> io::Result<TempDir> {
    let dir = shippable(name, &[], PACKAGE)?;
    assert_eq!(release(&dir, &["verify"])?.0, Some(0));
    Ok(dir)
}

#[test]
fn e23_t06_c1_the_run_is_started_and_waited_for_and_a_failed_or_missing_one_stops() -> io::Result<()>
{
    let dir = on_the_host_project("ship-host-start")?;
    let (code, text) = ship_on_the_host(&dir, "up", "success", ASSETS)?;
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(
        log.contains("workflow|run|release.yml|--ref|v1.0.0|"),
        "{log}"
    );
    assert!(remote(&dir, &["tag", "--list"])?.contains("v1.0.0"));

    // A run that failed stops it with the reason.
    let dir = on_the_host_project("ship-host-failed")?;
    let (code, text) = ship_on_the_host(&dir, "up", "failure", "")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("the run 101 of v1.0.0 failed (the run ended: failure)"),
        "{text}"
    );
    assert!(!text.contains("is shipped"), "{text}");

    // No run starts at all.
    let dir = on_the_host_project("ship-host-norun")?;
    let (code, text) = ship_on_the_host(&dir, "norun", "success", ASSETS)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("no run of v1.0.0 started"), "{text}");
    Ok(())
}

/// The runs that the stand-in holds for the tag, the newest first.
fn runs_of(dir: &TempDir) -> std::path::PathBuf {
    dir.path().join(".git/gh-state/run-v1.0.0")
}

#[test]
fn e25_t05_c2_packages_built_here_are_the_ones_of_the_release() -> io::Result<()> {
    let dir = on_the_host_project("ship-here-only")?;
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(!log.contains("workflow|run"), "{log}");
    let made = dir.path().join(".git/devflow/release/1.0.0");
    let published = log
        .lines()
        .find(|line| line.starts_with("release|create"))
        .unwrap_or_default();
    for name in ASSETS.split_whitespace() {
        let file = made.join(name);
        assert!(file.is_file(), "{name}");
        assert!(published.contains(&format!("{}|", file.display())), "{log}");
    }

    // A build on the host failed after one package. Built here now, all of them come from here.
    let dir = on_the_host_project("ship-here-after-host")?;
    let one = "tool-1.0.0-linux_x64.tar.gz";
    let (code, text) = ship_on_the_host(&dir, "up", "failure", one)?;
    assert_ne!(code, Some(0), "{text}");
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert_eq!(log.matches("workflow|run").count(), 1, "{log}");
    let added = log
        .lines()
        .find(|line| line.starts_with("release|upload|v1.0.0|--clobber|"))
        .unwrap_or_default();
    for name in ASSETS.split_whitespace() {
        assert!(added.contains(&format!("/{name}|")), "{log}");
    }
    Ok(())
}

#[test]
fn e25_t09_c1_packages_from_here_wait_until_the_run_on_the_host_has_ended() -> io::Result<()> {
    let dir = on_the_host_project("ship-here-while-host")?;
    let (code, text) = ship_on_the_host(&dir, "up", "running", "")?;
    assert_ne!(code, Some(0), "{text}");
    // The run would replace what is built here when it ends.
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("the run 101 of v1.0.0 still builds"),
        "{text}"
    );
    assert!(
        text.contains("Wait until it ends, or cancel it on"),
        "{text}"
    );
    assert!(!calls(&dir).contains("release|upload"), "{text}");
    fs::write(runs_of(&dir), "101 completed cancelled\n")?;
    let (code, text) = ship(&dir, "yes\nhere\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(calls(&dir).contains("release|upload"), "{text}");
    Ok(())
}

#[test]
fn e25_t05_c3_an_older_run_of_the_same_tag_does_not_count() -> io::Result<()> {
    for (name, older, end, expected) in [
        ("ship-older-failed", "completed failure", "success", true),
        ("ship-older-passed", "completed success", "failure", false),
    ] {
        let dir = on_the_host_project(name)?;
        fs::create_dir_all(dir.path().join(".git/gh-state"))?;
        fs::write(runs_of(&dir), format!("50 {older}\n"))?;
        let assets = if expected { ASSETS } else { "" };
        let (code, text) = ship_on_the_host(&dir, "up", end, assets)?;
        assert_eq!(code == Some(0), expected, "{name}: {text}");
        assert!(text.contains("The run 101 of v1.0.0 was started"), "{text}");
        assert!(text.contains("waiting for the run 101"), "{text}");
    }
    Ok(())
}

#[test]
fn e25_t05_c4_after_a_failed_run_the_same_command_starts_a_new_one() -> io::Result<()> {
    let dir = on_the_host_project("ship-host-new-run")?;
    let (code, text) = ship_on_the_host(&dir, "up", "failure", "")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("starts a new one"), "{text}");
    let merge = remote(&dir, &["rev-parse", "refs/tags/v1.0.0^{commit}"])?;
    let (code, text) = ship_on_the_host(&dir, "up", "success", ASSETS)?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("waiting for the run 102"), "{text}");
    assert_eq!(
        remote(&dir, &["rev-parse", "refs/tags/v1.0.0^{commit}"])?,
        merge
    );
    let log = calls(&dir);
    assert_eq!(log.matches("workflow|run").count(), 2, "{log}");
    assert_eq!(log.matches("pr|create").count(), 1, "{log}");
    assert_eq!(log.matches("release|create").count(), 1, "{log}");
    assert_eq!(remote(&dir, &["tag", "--list"])?.trim(), "v1.0.0");
    Ok(())
}

#[test]
fn e23_t06_c2_a_release_with_a_package_missing_is_not_shipped() -> io::Result<()> {
    let dir = on_the_host_project("ship-host-missing")?;
    let only_mac = "tool-1.0.0-macos_arm64.tar.gz tool-1.0.0-macos_arm64.tar.gz.sha256";
    let (code, text) = ship_on_the_host(&dir, "up", "success", only_mac)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("lacks tool-1.0.0-linux_x64.tar.gz"), "{text}");
    assert!(
        text.contains("tool-1.0.0-linux_x64.tar.gz.sha256"),
        "{text}"
    );
    assert!(!text.contains("is shipped"), "{text}");
    let (code, text) = {
        let dir = on_the_host_project("ship-host-all")?;
        ship_on_the_host(&dir, "up", "success", ASSETS)?
    };
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Release 1.0.0 is shipped"), "{text}");
    assert!(text.contains("published with 4 files"), "{text}");
    Ok(())
}

#[test]
fn e23_t06_c3_a_stopped_ship_goes_on_from_the_run_without_a_second_tag_or_release() -> io::Result<()>
{
    let dir = on_the_host_project("ship-host-again")?;
    let (code, text) = ship_on_the_host(&dir, "up", "running", "")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("did not end in time"), "{text}");
    let merge = remote(&dir, &["rev-parse", "refs/tags/v1.0.0^{commit}"])?;
    assert!(text.contains("what is done is not repeated"), "{text}");

    // It is waited for as long as it goes on.
    let (code, text) = ship_on_the_host(&dir, "up", "running", "")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("waiting for the run 101"), "{text}");

    // The run ends well with its files.
    fs::write(runs_of(&dir), "101 completed success\n")?;
    fs::write(
        dir.path().join(".git/gh-state/release-v1.0.0"),
        format!("{}\n", ASSETS.replace(' ', "\n")),
    )?;
    let (code, text) = ship_on_the_host(&dir, "up", "success", "")?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(
        remote(&dir, &["rev-parse", "refs/tags/v1.0.0^{commit}"])?,
        merge
    );
    let log = calls(&dir);
    assert_eq!(log.matches("pr|create").count(), 1, "{log}");
    assert_eq!(log.matches("release|create").count(), 1, "{log}");
    assert_eq!(log.matches("workflow|run").count(), 1, "{log}");
    Ok(())
}

#[test]
fn e25_t04_c2_release_verify_finds_no_package_of_the_working_copy() -> io::Result<()> {
    let dir = on_release("release-packages", "test -d .", &[("lint", "sh find.sh")])?;
    install_a_package(&dir)?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        proof(&dir).contains("Result: not verified: lint failed\n"),
        "{}",
        proof(&dir)
    );
    // The setup that installs the package makes the same project green.
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    let setup = "\nsetup: mkdir -p packages/left-pad\n";
    fs::write(config, text.replace("\nsetup:\n", setup))?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

/// The folders of the worktrees that git lists, without the working copy itself.
fn worktrees(dir: &TempDir) -> io::Result<Vec<String>> {
    let list = dir.git_answer(&["worktree", "list", "--porcelain"])?;
    let folders = list
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "));
    Ok(folders.skip(1).map(ToOwned::to_owned).collect())
}

#[test]
fn e25_t04_c1_a_copy_lies_outside_the_project_and_is_used_again() -> io::Result<()> {
    let dir = on_release("release-copy-place", "test -d .", &[])?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let copies = worktrees(&dir)?;
    assert!(!copies.is_empty());
    for copy in &copies {
        assert!(!Path::new(copy).starts_with(dir.path()), "{copy}");
        assert!(Path::new(copy).starts_with(dir.copies()), "{copy}");
    }
    let left = Path::new(&copies[0]).join("left-by-a-check");
    fs::write(&left, "")?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(worktrees(&dir)?, copies);
    assert!(left.exists());

    // The project was deleted and cloned to the same path: its new git folder knows no copy.
    fs::remove_dir_all(dir.path().join(".git/worktrees"))?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(worktrees(&dir)?, copies);
    assert!(!left.exists());
    Ok(())
}

#[test]
fn e25_t04_c3_the_copies_of_an_older_devflow_are_removed_and_its_records_stay() -> io::Result<()> {
    let dir = on_release("release-old-copies", "test -d .", &[])?;
    let records = dir.path().join(".git/devflow");
    let of_the_developer = dir.copies().join("of-the-developer");
    for folder in [
        records.join("release"),
        records.join("epic"),
        records.join("package-0.9.0-linux_x64"),
        of_the_developer.clone(),
    ] {
        let folder = folder.display().to_string();
        dir.git(&["worktree", "add", "--quiet", "--detach", &folder])?;
    }
    let kept = [
        ("release/0.9.0.md", "a proof"),
        ("release/0.9.0/tool.tar.gz", "a package"),
        ("epic-verify.result", "passed"),
    ];
    fs::create_dir_all(records.join("release/0.9.0"))?;
    fs::create_dir_all(records.join("release/target"))?;
    for (file, text) in kept {
        fs::write(records.join(file), text)?;
    }
    for _ in 0..2 {
        let (code, text) = release(&dir, &["verify"])?;
        assert_eq!(code, Some(0), "{text}");
        for (file, text) in kept {
            assert_eq!(fs::read_to_string(records.join(file))?, text, "{file}");
        }
    }
    let mut names: Vec<_> = fs::read_dir(records.join("release"))?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<io::Result<_>>()?;
    names.sort();
    assert_eq!(names, ["0.9.0", "0.9.0.md", "1.0.0.md"]);
    for gone in ["epic", "package-0.9.0-linux_x64", "release-kept"] {
        assert!(!records.join(gone).exists(), "{gone}");
    }
    let listed = worktrees(&dir)?;
    let inside = |folder: &String| Path::new(folder).starts_with(dir.path());
    assert!(!listed.iter().any(inside), "{listed:?}");
    assert!(listed.contains(&of_the_developer.display().to_string()));
    Ok(())
}

#[test]
fn e25_t04_c4_a_decision_record_names_the_place_of_the_copies() {
    let record = include_str!("../../docs/architecture/adr/0011-place-of-the-copies.md");
    for part in [
        "Status: accepted",
        "~/.devflow/copies/",
        "DEVFLOW_HOME",
        "## Options",
        "deleted project",
    ] {
        assert!(record.contains(part), "{part}");
    }
}

#[test]
fn e27_t02_c2_the_full_qa_of_a_release_runs_every_check_whatever_when_says() -> io::Result<()> {
    let dir = on_release("release-when", "test -d .", &[])?;
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    fs::write(
        &config,
        format!("{text}when:\n  format: epic\n  lint: epic\n  build: epic\n"),
    )?;
    dir.commit_all()?;
    let (code, text) = release(&dir, &["verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let proof = proof(&dir);
    for check in CHECKS {
        assert!(
            proof.contains(&format!("- {check}: passed")),
            "{check}: {proof}"
        );
    }
    Ok(())
}

#[test]
fn e28_t01_c5_the_release_notes_show_the_criterion_with_its_id() {
    let epic = EPIC.replace("- A card is paid.", "- E02-C1: A card is paid.");
    let dir = project("release-notes-ids", READY).unwrap();
    fs::create_dir_all(dir.path().join("docs/plan/E02-payment")).unwrap();
    fs::write(dir.path().join("docs/plan/E02-payment/epic.md"), epic).unwrap();
    dir.commit_all().unwrap();
    dir.git(&["tag", "v0.1.0"]).unwrap();
    let (code, text) = release(&dir, &["start", "0.2.0"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let notes = fs::read_to_string(dir.path().join("docs/releases/0.2.0.md")).unwrap();
    assert!(notes.contains("- E02-C1: A card is paid.\n"), "{notes}");
}
