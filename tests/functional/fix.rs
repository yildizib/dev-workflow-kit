//! `devflow fix start`: a hotfix epic on its own branch, cut from `main`.

use std::fs;
use std::io;

use crate::epic_start::{PLAN, project};
use crate::hook_branches::git;
use crate::release::{gh_env, set_up, shippable, with_setup};
use crate::repository::TempDir;
use crate::task_start::{EPIC, TASKS, project_with, run};
use crate::task_verify::{CONFIG, change, read, tests};

/// A project with `main` at the tag `v0.1.0` and `develop` one commit further.
fn released(name: &str) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    dir.git(&["branch", "main"])?;
    dir.git(&["tag", "v0.1.0", "main"])?;
    fs::write(dir.path().join("later.txt"), "later\n")?;
    dir.commit_all()?;
    Ok(dir)
}

fn fix_start(dir: &TempDir, words: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args = [&["fix", "start"], words].concat();
    let output = dir.devflow_with_name(dir.path(), &args)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

#[test]
fn e13_t01_c1_a_hotfix_is_cut_from_main_with_the_next_id_and_its_own_release() -> io::Result<()> {
    let dir = released("fix-start")?;
    let main = dir.git_answer(&["rev-parse", "main"])?;
    let (code, said) = fix_start(&dir, &["card-crash"])?;
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"])?.trim(),
        "hotfix/E04-card-crash"
    );
    assert_eq!(dir.git_answer(&["merge-base", "HEAD", "main"])?, main);
    assert!(!dir.path().join("later.txt").exists());
    let plan = fs::read_to_string(dir.path().join("docs/plan/plan.md"))?;
    assert!(plan.contains("## Release 0.1.1: hotfix"), "{plan}");
    assert!(plan.contains("### E04 card-crash"), "{plan}");
    assert!(plan.contains("| fix: hotfix"), "{plan}");
    let folder = dir.path().join("docs/plan/E04-card-crash");
    assert!(folder.join("epic.md").exists() && folder.join("tasks.md").exists());
    Ok(())
}

#[test]
fn e13_t01_c2_it_works_beside_an_open_epic_and_refuses_a_second_fix() -> io::Result<()> {
    let dir = released("fix-beside")?;
    let plan = fs::read_to_string(dir.path().join("docs/plan/plan.md"))?;
    let open = plan.replace(
        "### E02 payment\nstatus: planned",
        "### E02 payment\nstatus: in_progress",
    );
    fs::write(dir.path().join("docs/plan/plan.md"), open)?;
    dir.commit_all()?;
    let (code, said) = fix_start(&dir, &["one"])?;
    assert_eq!(code, Some(0), "{said}");
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "develop"])?;
    let (code, said) = fix_start(&dir, &["two"])?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("only one fix epic"), "{said}");
    Ok(())
}

#[test]
fn e13_t01_c2_it_refuses_a_bad_topic_no_tag_and_no_main() -> io::Result<()> {
    let dir = released("fix-bad-topic")?;
    let (code, said) = fix_start(&dir, &["not a topic"])?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("not a topic"), "{said}");

    let untagged = project("fix-no-tag", PLAN)?;
    untagged.git(&["branch", "main"])?;
    let (code, said) = fix_start(&untagged, &["crash"])?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("no tag"), "{said}");

    let no_main = project("fix-no-main", PLAN)?;
    no_main.git(&["tag", "v0.1.0"])?;
    let (code, said) = fix_start(&no_main, &["crash"])?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("main"), "{said}");
    Ok(())
}

const RED: &str = "# Release 0.1.0: full QA\n\nFingerprint: abc\n\nResult: not verified: lint failed, the history holds secrets\n";

/// A project with the branch `release/0.1.0`, and `develop` one commit further.
fn with_release_branch(name: &str, proof: Option<&str>) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    dir.name_the_committer()?;
    dir.git(&["branch", "release/0.1.0"])?;
    fs::write(dir.path().join("later.txt"), "later\n")?;
    dir.commit_all()?;
    if let Some(proof) = proof {
        let file = dir.path().join(".git/devflow/release/0.1.0.md");
        fs::create_dir_all(dir.path().join(".git/devflow/release"))?;
        fs::write(file, proof)?;
    }
    Ok(dir)
}

#[test]
fn e13_t02_c1_a_release_fix_is_cut_from_the_release_with_the_failures_as_work() -> io::Result<()> {
    let dir = with_release_branch("fix-release", Some(RED))?;
    let release = dir.git_answer(&["rev-parse", "release/0.1.0"])?;
    let (code, said) = fix_start(&dir, &["qa", "--release", "0.1.0"])?;
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"])?.trim(),
        "hotfix/E04-qa"
    );
    assert_eq!(
        dir.git_answer(&["merge-base", "HEAD", "release/0.1.0"])?,
        release
    );
    let plan = fs::read_to_string(dir.path().join("docs/plan/plan.md"))?;
    assert!(plan.contains("| fix: release"), "{plan}");
    assert!(
        plan.find("### E03 refund") < plan.find("### E04 qa"),
        "{plan}"
    );
    assert_eq!(plan.matches("## Release").count(), 1, "{plan}");
    let tasks = fs::read_to_string(dir.path().join("docs/plan/E04-qa/tasks.md"))?;
    assert!(tasks.contains("## T01 "), "{tasks}");
    Ok(())
}

#[test]
fn e13_t02_c2_it_refuses_no_release_branch_no_proof_and_a_green_proof() -> io::Result<()> {
    let args = ["qa", "--release", "0.1.0"];
    let none = project("fix-release-none", PLAN)?;
    let (code, said) = fix_start(&none, &args)?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("no release branch"), "{said}");

    let unproved = with_release_branch("fix-release-no-proof", None)?;
    let (code, said) = fix_start(&unproved, &args)?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("no proof"), "{said}");

    let green = "# Release 0.1.0: full QA\n\nFingerprint: abc\n\nResult: verified\n";
    let done = with_release_branch("fix-release-green", Some(green))?;
    let (code, said) = fix_start(&done, &args)?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("nothing to fix"), "{said}");
    Ok(())
}

pub const CHECK: &str =
    "#!/bin/sh\necho \"$1\" >> .git/checks.log\nif [ \"$1\" = tests ]; then . ./tests.sh; fi\n";
const GREEN: [(&str, &str); 3] = [
    ("card::e02_t01_c1_refuses", "ok"),
    ("card::e02_t01_c2_shows", "ok"),
    ("bank::e02_t02_c1_pays", "ok"),
];
const PROOF: &str = "docs/plan/E02-payment/proofs/epic.md";

/// A fix epic on its branch, with two tasks that no task branch ever closes.
fn fix_epic(name: &str, script: &str) -> io::Result<TempDir> {
    let dir = project_with(name, EPIC, TASKS)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), CONFIG)?;
    let version = concat!(env!("CARGO_PKG_VERSION"), "\n");
    fs::write(dir.path().join(".devflow/version"), version)?;
    fs::write(dir.path().join(".gitignore"), "/.devflow/bin/\n/reports/\n")?;
    fs::write(dir.path().join("check.sh"), CHECK)?;
    fs::write(dir.path().join("tests.sh"), script)?;
    let plan = dir.path().join("docs/plan/plan.md");
    let text = fs::read_to_string(&plan)?;
    fs::write(
        &plan,
        text.replace("depends: none", "depends: none | fix: hotfix"),
    )?;
    dir.git(&["branch", "-m", "hotfix/E02-payment"])?;
    dir.commit_all()?;
    Ok(dir)
}

#[test]
fn e13_t03_c1_the_checks_of_a_task_and_every_criterion_run_and_the_proof_is_written()
-> io::Result<()> {
    let dir = fix_epic("fix-verify", &tests(&GREEN))?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Epic E02 payment is verified"), "{text}");
    // The checks of a task, not the medium QA.
    assert!(
        text.contains("tests") && !text.contains("functional"),
        "{text}"
    );
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| E02-T02-C1 |"), "{proof}");

    // A red test and a criterion without a test are named.
    let other = ("bank::e02_t02_c1_pays", "ok");
    let red = tests(&[("card::e02_t01_c1_refuses", "FAILED"), other]);
    for (script, named) in [
        (red, "E02-T01-C1 is red"),
        (tests(&[other]), "E02-T01-C1 is empty"),
    ] {
        change(&dir, "tests.sh", &script)?;
        let (code, text) = run(&dir, &["fix", "verify"])?;
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains(named), "{text}");
        dir.commit_all()?;
    }
    Ok(())
}

#[test]
fn e27_t01_c5_a_fix_epic_runs_no_functional_screen_or_end_to_end_check() -> io::Result<()> {
    let dir = fix_epic("fix-verify-light", &tests(&GREEN))?;
    let config = CONFIG.replace("  screen: none\n", "").replace(
        "not_applicable:",
        "  screen: sh check.sh screen\nnot_applicable:",
    );
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    for check in ["functional", "screen", "end_to_end"] {
        assert!(!text.contains(check), "{text}");
    }
    Ok(())
}

#[test]
fn e13_t03_c2_the_review_works_on_a_fix_branch_for_the_code_of_the_proof() -> io::Result<()> {
    let dir = fix_epic("fix-review", &tests(&GREEN))?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    let (code, text) = run(&dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("The review of E02 is complete"), "{text}");
    // An epic is not checked by `fix verify`, and a fix epic is not checked by `epic verify`.
    let (code, text) = run(&dir, &["epic", "verify"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("fix verify"), "{text}");
    Ok(())
}

const HOTFIX_PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 1.0.1: hotfix

Must have:
- crash is fixed

### E02 payment
status: in_progress | depends: none | fix: hotfix
Goal: It pays again.
Out of scope: refunds
";

const HOTFIX_TASKS: &str = "\
# E02 payment: tasks

## T01 crash
status: planned | issue: | branch: | pr: | depends: none
Goal: The crash is gone.
- [ ] E02-T01-C1 [manual]: The crash is gone.
Out of scope: refunds
Documents: none
";

fn commit(dir: &TempDir, message: &str) -> io::Result<()> {
    dir.git(&["add", "-A"])?;
    let args = [
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "--quiet",
        "--message",
        message,
    ];
    git(dir, &args).map(|_| ())
}

/// A fix epic on its branch with this plan, with a remote, the stand-in `gh` and the notes of the
/// release; not yet verified.
fn fix_base(name: &str, plan: &str, extra: &str) -> io::Result<TempDir> {
    let dir = shippable(name, &[], extra)?;
    fix_branch(&dir, plan)?;
    Ok(dir)
}

/// The branch of the fix epic, with the epic committed.
fn fix_branch(dir: &TempDir, plan: &str) -> io::Result<()> {
    dir.git(&["checkout", "--quiet", "-b", "hotfix/E02-payment"])?;
    let folder = dir.path().join("docs/plan/E02-payment");
    fs::create_dir_all(&folder)?;
    fs::write(dir.path().join("docs/plan/plan.md"), plan)?;
    fs::write(folder.join("epic.md"), epic_with_issue())?;
    fs::write(folder.join("tasks.md"), HOTFIX_TASKS)?;
    fs::remove_file(dir.path().join("docs/releases/1.0.0.md"))?;
    commit(dir, "E02: Plan the epic")?;
    Ok(())
}

/// Verifies the epic and reviews it, as the agent does before the developer ships.
fn prove(dir: &TempDir) -> io::Result<()> {
    let (code, text) = run(dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    commit(dir, "E02: Record the proof")?;
    let (code, text) = run(dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    commit(dir, "E02: Record the review")
}

/// A hotfix epic that is verified and reviewed, with the tag `v1.0.0` on `main`.
fn shippable_hotfix(name: &str, extra: &str) -> io::Result<TempDir> {
    let dir = fix_base(name, HOTFIX_PLAN, extra)?;
    dir.git(&["tag", "v1.0.0", "main"])?;
    prove(&dir)?;
    Ok(dir)
}

const RELEASE_FIX_PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 1.0.0: first

Must have:
- a card can be saved

### E02 payment
status: in_progress | depends: none | fix: release
Goal: The QA is green.
Out of scope: refunds
";

/// A release fix, cut from `release/1.0.0`, which is on the remote.
fn release_fix(name: &str) -> io::Result<TempDir> {
    let dir = shippable(name, &[], "")?;
    dir.git(&["push", "--quiet", "origin", "release/1.0.0"])?;
    dir.git(&["checkout", "--quiet", "-b", "hotfix/E02-payment"])?;
    let folder = dir.path().join("docs/plan/E02-payment");
    fs::create_dir_all(&folder)?;
    fs::write(dir.path().join("docs/plan/plan.md"), RELEASE_FIX_PLAN)?;
    fs::write(folder.join("epic.md"), epic_with_issue())?;
    fs::write(folder.join("tasks.md"), HOTFIX_TASKS)?;
    commit(&dir, "E02: Plan the epic")?;
    Ok(dir)
}

fn fix_ship(dir: &TempDir, version: &str, typed: &str) -> io::Result<(Option<i32>, String)> {
    let words = ["fix", "ship", version];
    let words = if version.is_empty() {
        &words[..2]
    } else {
        &words[..]
    };
    let output = dir.devflow_in_terminal_with(words, typed, &gh_env(dir))?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

#[test]
fn e13_t04_c1_a_hotfix_ships_only_with_review_proof_version_qa_and_the_developer() -> io::Result<()>
{
    let dir = shippable_hotfix("fix-ship-gate", "")?;
    // An agent, or a command with no terminal.
    let (code, text) = run(&dir, &["fix", "ship", "1.0.1"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("only the developer ships"), "{text}");
    // The version must be the next patch after the last tag.
    let (code, text) = fix_ship(&dir, "1.1.0", "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("next patch version after the last tag: 1.0.1"),
        "{text}"
    );
    // The answer must be yes.
    let (code, text) = fix_ship(&dir, "1.0.1", "no\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("was not shipped"), "{text}");
    assert!(dir.git_answer(&["tag", "--list", "v1.0.1"])?.is_empty());
    // Other code than the one that was proved and reviewed.
    fs::write(dir.path().join("late.txt"), "late\n")?;
    commit(&dir, "E02: late")?;
    let (code, text) = fix_ship(&dir, "1.0.1", "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("is for other code"), "{text}");
    Ok(())
}

#[test]
fn e13_t04_c2_a_hotfix_is_merged_into_main_tagged_and_published() -> io::Result<()> {
    let dir = shippable_hotfix("fix-ship-all", "")?;
    let (code, text) = fix_ship(&dir, "1.0.1", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Hotfix 1.0.1 is shipped"), "{text}");
    let notes = fs::read_to_string(dir.path().join("docs/releases/1.0.1.md"))?;
    assert!(notes.contains("## E02 payment"), "{notes}");
    // The notes are one commit by devflow.
    let subject = dir.git_answer(&["log", "-1", "--format=%s", "--", "docs/releases/1.0.1.md"])?;
    assert!(
        subject.contains("Write the release notes of the hotfix"),
        "{subject}"
    );
    let log = crate::task_pull_request::calls(&dir);
    assert!(
        log.contains("pr|create|--base|main|--head|hotfix/E02-payment|--title|Hotfix 1.0.1|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|1|--merge|--match-head-commit|"),
        "{log}"
    );
    assert!(log.contains("release|create|v1.0.1|--verify-tag|"), "{log}");
    let merge = crate::task_pull_request::remote(&dir, &["rev-parse", "refs/heads/main"])?;
    assert_eq!(
        crate::task_pull_request::remote(&dir, &["rev-parse", "refs/tags/v1.0.1^{commit}"])?,
        merge
    );
    let parents = crate::task_pull_request::remote(&dir, &["log", "-1", "--format=%P", &merge])?;
    assert_eq!(parents.split_whitespace().count(), 2, "{parents}");
    Ok(())
}

#[test]
fn e13_t05_c1_a_release_fix_needs_proof_and_review_and_is_squashed_into_the_release()
-> io::Result<()> {
    let dir = release_fix("fix-ship-release")?;
    // An agent, or a command with no terminal.
    let (code, text) = run(&dir, &["fix", "ship"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("only the developer ships"), "{text}");
    // No proof yet.
    let (code, text) = fix_ship(&dir, "", "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("has no proof"), "{text}");
    prove(&dir)?;
    // A version is not given for a release fix.
    let (code, text) = fix_ship(&dir, "1.0.1", "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("without one"), "{text}");
    // The answer must be yes, and then nothing is done on GitHub.
    let (code, text) = fix_ship(&dir, "", "no\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(
        crate::task_pull_request::calls(&dir)
            .lines()
            .all(|line| !line.contains("pr|create"))
    );
    let (code, text) = fix_ship(&dir, "", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    let log = crate::task_pull_request::calls(&dir);
    assert!(
        log.contains("pr|create|--base|release/1.0.0|--head|hotfix/E02-payment|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|1|--squash|--match-head-commit|"),
        "{log}"
    );
    Ok(())
}

#[test]
fn e13_t05_c2_after_the_merge_the_epic_is_completed_its_issue_closed_and_its_branch_gone()
-> io::Result<()> {
    let dir = release_fix("fix-ship-release-after")?;
    prove(&dir)?;
    let (code, text) = fix_ship(&dir, "", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("`devflow release verify` runs the full QA again"),
        "{text}"
    );
    let plan = dir.git_answer(&["show", "release/1.0.0:docs/plan/plan.md"])?;
    assert!(
        plan.contains("status: completed | depends: none | fix: release"),
        "{plan}"
    );
    let remote =
        crate::task_pull_request::remote(&dir, &["rev-parse", "refs/heads/release/1.0.0"])?;
    assert_eq!(dir.git_answer(&["rev-parse", "release/1.0.0"])?, remote);
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"])?.trim(),
        "release/1.0.0"
    );
    assert!(
        dir.git_answer(&["branch", "--list", "hotfix/*"])?
            .trim()
            .is_empty()
    );
    let heads = crate::task_pull_request::remote(&dir, &["branch", "--list", "hotfix/*"])?;
    assert!(heads.trim().is_empty(), "{heads}");
    let log = crate::task_pull_request::calls(&dir);
    assert!(log.contains("issue|close|5|"), "{log}");
    Ok(())
}

/// The epic file of the shared fixtures, with an issue number.
fn epic_with_issue() -> String {
    EPIC.replace(
        "Status: accepted (2026-12-21)\n",
        "Status: accepted (2026-12-21)\n\nIssue: github#5\n",
    )
}

const BASE_PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 1.0.0: first

Must have:
- a card can be saved

### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest
";

const HOTFIX_BLOCK: &str = "\
## Release 1.0.1: hotfix

Must have:
- crash is fixed

### E02 payment
status: in_progress | depends: none | fix: hotfix
Goal: It pays again.
Out of scope: refunds
";

/// A hotfix that is shipped, and still on its branch. With `diverged`, the plan of `develop` has
/// changed at its end since the hotfix was cut, where the plan of the hotfix has changed too.
fn shipped_hotfix(name: &str, diverged: bool) -> io::Result<TempDir> {
    shipped_hotfix_of(shippable(name, &[], "")?, diverged)
}

/// The same from the project `dir`, on its release branch.
fn shipped_hotfix_of(dir: TempDir, diverged: bool) -> io::Result<TempDir> {
    dir.git(&["checkout", "--quiet", "develop"])?;
    fs::write(dir.path().join("docs/plan/plan.md"), BASE_PLAN)?;
    dir.git(&["add", "docs/plan/plan.md"])?;
    let hooks = "core.hooksPath=/dev/null";
    git(
        &dir,
        &["-c", hooks, "commit", "--quiet", "--message", "base plan"],
    )?;
    git(
        &dir,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "push",
            "--quiet",
            "origin",
            "develop",
        ],
    )?;
    dir.git(&["checkout", "--quiet", "release/1.0.0"])?;
    git(
        &dir,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "merge",
            "--quiet",
            "--no-edit",
            "develop",
        ],
    )?;
    dir.script(
        "bin/gh",
        &fs::read_to_string(dir.path().join("bin/gh")).unwrap_or_default(),
    )?;
    fix_branch(&dir, &format!("{BASE_PLAN}\n{HOTFIX_BLOCK}"))?;
    dir.git(&["tag", "v1.0.0", "main"])?;
    prove(&dir)?;
    let (code, text) = fix_ship(&dir, "1.0.1", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    if diverged {
        let later = dir.path().join("later-tree");
        let later = later.display().to_string();
        dir.git(&["worktree", "add", "--quiet", &later, "develop"])?;
        let plan = format!(
            "{BASE_PLAN}\n### E03 later\nstatus: planned | depends: E01\nGoal: Later.\nOut of scope: now\n"
        );
        fs::write(std::path::Path::new(&later).join("docs/plan/plan.md"), plan)?;
        git(&dir, &["-C", &later, "add", "-A"])?;
        let hooks = "core.hooksPath=/dev/null";
        git(
            &dir,
            &[
                "-c",
                hooks,
                "-C",
                &later,
                "commit",
                "--quiet",
                "--message",
                "later epic",
            ],
        )?;
        git(
            &dir,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "push",
                "--quiet",
                "origin",
                "develop",
            ],
        )?;
        dir.git(&["worktree", "remove", "--force", &later])?;
    }
    Ok(dir)
}

fn fix_finish(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_in_terminal_with(&["fix", "finish"], "", &gh_env(dir))?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

#[test]
fn e13_t06_c1_finish_merges_the_hotfix_into_develop_by_pull_request_and_closes_the_issue()
-> io::Result<()> {
    let dir = shipped_hotfix("fix-finish", false)?;
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("The checks of a task run on the result of the merge"),
        "{text}"
    );
    assert!(text.contains("Hotfix 1.0.1 is finished"), "{text}");
    let log = crate::task_pull_request::calls(&dir);
    assert!(
        log.contains("pr|create|--base|develop|--head|hotfix/E02-payment|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|2|--merge|--match-head-commit|"),
        "{log}"
    );
    assert!(log.contains("issue|close|5|"), "{log}");
    let plan = dir.git_answer(&["show", "develop:docs/plan/plan.md"])?;
    assert!(
        plan.contains("status: completed | depends: none | fix: hotfix"),
        "{plan}"
    );
    Ok(())
}

#[test]
fn e13_t06_c1_a_plan_that_changed_on_both_sides_is_brought_together() -> io::Result<()> {
    let dir = shipped_hotfix("fix-finish-plan", true)?;
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let plan = dir.git_answer(&["show", "develop:docs/plan/plan.md"])?;
    assert!(
        plan.contains("### E03 later") && plan.contains("### E02 payment"),
        "{plan}"
    );
    Ok(())
}

#[test]
fn e13_t06_c2_the_branches_go_after_the_merge_the_tag_stays_and_an_unshipped_hotfix_is_refused()
-> io::Result<()> {
    let dir = shipped_hotfix("fix-finish-after", false)?;
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"])?.trim(),
        "develop"
    );
    assert!(
        dir.git_answer(&["branch", "--list", "hotfix/*"])?
            .trim()
            .is_empty()
    );
    let heads = crate::task_pull_request::remote(&dir, &["branch", "--list", "hotfix/*"])?;
    assert!(heads.trim().is_empty(), "{heads}");
    assert!(
        dir.git_answer(&["tag", "--list", "v1.0.1"])?
            .contains("v1.0.1")
    );

    // A hotfix that was not shipped is not finished, and nothing is changed.
    let open = shippable_hotfix("fix-finish-open", "")?;
    let (code, text) = fix_finish(&open)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("is not shipped"), "{text}");
    assert_eq!(
        open.git_answer(&["branch", "--show-current"])?.trim(),
        "hotfix/E02-payment"
    );
    Ok(())
}

fn status(dir: &TempDir) -> io::Result<String> {
    let output = dir.devflow_with_name(dir.path(), &["status"])?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok(String::from_utf8_lossy(&text).into_owned())
}

#[test]
fn e13_t07_c1_status_shows_the_fix_epic_beside_the_open_epic() -> io::Result<()> {
    let dir = released("fix-status")?;
    let plan = fs::read_to_string(dir.path().join("docs/plan/plan.md"))?;
    let open = plan.replace(
        "### E02 payment\nstatus: planned",
        "### E02 payment\nstatus: in_progress",
    );
    fs::write(dir.path().join("docs/plan/plan.md"), open)?;
    dir.commit_all()?;
    let (code, said) = fix_start(&dir, &["crash"])?;
    assert_eq!(code, Some(0), "{said}");
    // On the fix branch: the fix epic, named as one.
    let on_fix = status(&dir)?;
    assert!(on_fix.contains("Tasks of E04 crash (hotfix)"), "{on_fix}");
    assert!(
        on_fix.contains("Fix epic E04 crash is open on hotfix/E04-crash"),
        "{on_fix}"
    );
    // On develop: the open epic as before, and the fix epic beside it.
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "develop"])?;
    let on_develop = status(&dir)?;
    assert!(
        on_develop.contains("Tasks of E02 payment\n"),
        "{on_develop}"
    );
    assert!(
        !on_develop.contains("Tasks of E02 payment ("),
        "{on_develop}"
    );
    assert!(
        on_develop.contains("A fix epic is open on hotfix/E04-crash, beside the open epic"),
        "{on_develop}"
    );
    Ok(())
}

#[test]
fn e13_t07_c2_the_hooks_treat_a_fix_branch_as_an_epic_branch() -> io::Result<()> {
    let dir = crate::hook_branches::project("fix-hooks")?;
    dir.git(&["checkout", "--quiet", "-b", "hotfix/E04-crash", "develop"])?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let empty = ["commit", "--quiet", "--allow-empty", "--message"];
    let output = git(&dir, &[&empty[..], &["Fix the crash"]].concat())?;
    crate::hook_branches::assert_stopped(&dir, &output, "`E04: <what", &head)?;
    let output = git(&dir, &[&empty[..], &["E04: Fix the crash"]].concat())?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    // A commit with the ID of another epic is not for this branch.
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let output = git(&dir, &[&empty[..], &["E05: Fix the crash"]].concat())?;
    crate::hook_branches::assert_stopped(&dir, &output, "E04", &head)?;
    Ok(())
}

#[test]
fn e21_t01_c4_fix_verify_stops_on_a_hotfix_version_that_is_not_the_next_patch() -> io::Result<()> {
    let dir = fix_epic("fix-version", &tests(&GREEN))?;
    dir.git(&["tag", "v0.1.0"])?;
    let config = fs::read_to_string(dir.path().join(".devflow/config.yml"))?;
    change(
        &dir,
        ".devflow/config.yml",
        &format!("{config}\nversion: echo 0.1.0\n"),
    )?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("reports version 0.1.0") && text.contains("0.1.1"),
        "{text}"
    );
    change(
        &dir,
        ".devflow/config.yml",
        &format!("{config}\nversion: echo 0.1.1\n"),
    )?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e24_t04_c1_a_release_fix_is_named_in_the_notes_of_its_release() -> io::Result<()> {
    let dir = release_fix("fix-release-notes")?;
    // The fixture names its fix like an epic of the release, so the notes start without parts.
    fs::write(
        dir.path().join("docs/releases/1.0.0.md"),
        "# Release 1.0.0: first\n",
    )?;
    commit(&dir, "E02: Start the notes anew")?;
    prove(&dir)?;
    let (code, text) = fix_ship(&dir, "", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    let notes = dir.git_answer(&["show", "release/1.0.0:docs/releases/1.0.0.md"])?;
    assert!(notes.contains("\n## E02 payment\n"), "{notes}");
    assert!(notes.contains("- A card is accepted."), "{notes}");
    Ok(())
}

fn set_version(dir: &TempDir, version: &str) -> io::Result<()> {
    fs::write(dir.path().join("docs/version.txt"), format!("{version}\n"))?;
    commit(dir, "E02: Set the version")
}

const READS_VERSION: &str = "\nversion: cat docs/version.txt\n";

#[test]
fn e23_t04_c2_fix_ship_refuses_a_wrong_version_before_the_host_and_says_which() -> io::Result<()> {
    // A hotfix is shipped as the next patch.
    let dir = fix_base("fix-ship-version", HOTFIX_PLAN, READS_VERSION)?;
    dir.git(&["tag", "v1.0.0", "main"])?;
    set_version(&dir, "1.0.1")?;
    prove(&dir)?;
    set_version(&dir, "1.0.0")?;
    let (code, text) = fix_ship(&dir, "1.0.1", "yes\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("reports version 1.0.0"), "{text}");
    assert!(!text.contains("Ship hotfix"), "{text}");
    assert!(!crate::task_pull_request::calls(&dir).contains("pr|create"));
    Ok(())
}

#[test]
fn e23_t04_c3_fix_ship_with_the_right_version_asks_the_developer_and_an_agent_cannot_answer()
-> io::Result<()> {
    let dir = fix_base("fix-ship-question", HOTFIX_PLAN, READS_VERSION)?;
    dir.git(&["tag", "v1.0.0", "main"])?;
    set_version(&dir, "1.0.1")?;
    prove(&dir)?;
    let (code, text) = fix_ship(&dir, "1.0.1", "no\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("Ship hotfix 1.0.1?"), "{text}");
    assert!(text.contains("was not shipped"), "{text}");
    let (code, text) = run(&dir, &["fix", "ship", "1.0.1"])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("only the developer ships"), "{text}");
    Ok(())
}

const HOTFIX_PACKAGE: &str = "\nversion: cat docs/version.txt\npackage:\n  name: tool\n  files: out/tool\n  macos_arm64: mkdir -p out && echo mac > out/tool\n  linux_x64: mkdir -p out && echo linux > out/tool\n";

/// `fix ship 1.0.1` with these answers, and the stand-in as the workflow of the host.
fn hotfix_ship(dir: &TempDir, typed: &str, assets: &str) -> io::Result<(Option<i32>, String)> {
    let mut env: Vec<(&str, String)> = gh_env(dir).into_iter().collect();
    env.extend([
        ("GH_ASSETS", assets.to_owned()),
        ("DEVFLOW_RUN_WAIT", "0".to_owned()),
    ]);
    let output = dir.devflow_in_terminal_with(&["fix", "ship", "1.0.1"], typed, &env)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

pub fn packaged_hotfix(name: &str) -> io::Result<TempDir> {
    let dir = fix_base(name, HOTFIX_PLAN, HOTFIX_PACKAGE)?;
    dir.git(&["tag", "v1.0.0", "main"])?;
    set_version(&dir, "1.0.1")?;
    prove(&dir)?;
    Ok(dir)
}

#[test]
fn e23_t06_c4_fix_ship_takes_the_same_two_ways_to_the_packages() -> io::Result<()> {
    // Here: the packages are built before the tag is pushed.
    let dir = packaged_hotfix("fix-ship-here")?;
    let (code, text) = hotfix_ship(&dir, "yes\nhere\n", "")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Build the packages here or on GitHub?"),
        "{text}"
    );
    let log = crate::task_pull_request::calls(&dir);
    assert!(log.contains("release|create|v1.0.1|--verify-tag|"), "{log}");
    assert!(log.contains("tool-1.0.1-linux_x64.tar.gz"), "{log}");

    // On the host: the workflow attaches the files, and the ship checks them.
    let dir = packaged_hotfix("fix-ship-host")?;
    let assets = "tool-1.0.1-macos_arm64.tar.gz tool-1.0.1-macos_arm64.tar.gz.sha256";
    let (code, text) = hotfix_ship(&dir, "yes\nhost\n", assets)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("lacks tool-1.0.1-linux_x64.tar.gz"), "{text}");
    let all = format!("{assets} tool-1.0.1-linux_x64.tar.gz tool-1.0.1-linux_x64.tar.gz.sha256");
    let state = dir.path().join(".git/gh-state");
    let release = state.join("release-v1.0.1");
    let kept = fs::read_to_string(&release).unwrap_or_default();
    fs::write(&release, format!("{kept}{}\n", all.replace(' ', "\n")))?;
    let (code, text) = hotfix_ship(&dir, "yes\nhost\n", "")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Hotfix 1.0.1 is shipped"), "{text}");
    Ok(())
}

#[test]
fn e25_t03_c1_c3_the_full_qa_and_the_merge_of_a_hotfix_are_set_up_first() -> io::Result<()> {
    let dir = shippable("fix-setup", &[], "")?;
    with_setup(&dir)?;
    let dir = shipped_hotfix_of(dir, false)?;
    // `fix verify` works in the copy `epic`, and the full QA of `fix ship` in `release`.
    assert_eq!(set_up(&dir)?.last().map(String::as_str), Some("release"));
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(set_up(&dir)?, ["fix-finish"], "{text}");
    Ok(())
}

const FIX_FOLDER: &str = "docs/plan/E04-card-crash";

/// Fills in the frames that `fix start` wrote, so that the epic can be approved.
pub fn fill_in(dir: &TempDir, folder: &str, epic: &str) -> io::Result<()> {
    let about = dir.path().join(folder).join("epic.md");
    let text = fs::read_to_string(&about)?;
    fs::write(
        &about,
        text.replace(
            "## Epic criteria\n",
            &format!("## Epic criteria\n\n- {epic}-C1: It is gone.\n"),
        ),
    )?;
    let tasks = format!(
        "# {epic}: tasks\n\n## T01 crash\nstatus: planned | issue: | branch: | pr: | depends: none\n\
         Goal: The crash is gone.\n- [ ] {epic}-T01-C1: The crash is gone.\nOut of scope: refunds\n\
         Documents: none\n"
    );
    fs::write(dir.path().join(folder).join("tasks.md"), tasks)
}

/// A project whose release was merged into `main` as devflow does it: the merge commit on `main`
/// never comes into `develop`.
fn released_by_devflow(name: &str) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    dir.name_the_committer()?;
    merge_release(&dir)?;
    fs::write(dir.path().join("unreleased.txt"), "next\n")?;
    dir.commit_all()?;
    Ok(dir)
}

/// Merges `develop`, with one more commit, into `main` as devflow does it, and tags it v0.1.0.
fn merge_release(dir: &TempDir) -> io::Result<()> {
    dir.git(&["branch", "main"])?;
    fs::write(dir.path().join("later.txt"), "later\n")?;
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "main"])?;
    dir.git(&["merge", "--quiet", "--no-ff", "-m", "Release", "develop"])?;
    dir.git(&["tag", "v0.1.0"])?;
    dir.git(&["checkout", "--quiet", "develop"])
}

#[test]
fn e25_t01_c1_a_hotfix_after_a_release_of_devflow_is_approved() -> io::Result<()> {
    let dir = released_by_devflow("fix-approve-hotfix")?;
    let main = dir.git_answer(&["rev-parse", "main"])?;
    let (code, said) = fix_start(&dir, &["card-crash"])?;
    assert_eq!(code, Some(0), "{said}");
    fill_in(&dir, FIX_FOLDER, "E04")?;
    let (code, said) = run(&dir, &["epic", "start", "--approved"])?;
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD~1"])?, main);
    let about = read(&dir, &format!("{FIX_FOLDER}/epic.md"))?;
    assert!(about.contains("Status: accepted ("), "{about}");
    Ok(())
}

#[test]
fn e25_t01_c2_a_release_fix_is_approved_on_top_of_the_release_notes() -> io::Result<()> {
    let dir = with_release_branch("fix-approve-release", Some(RED))?;
    dir.git(&["checkout", "--quiet", "release/0.1.0"])?;
    fs::write(dir.path().join("notes.txt"), "0.1.0\n")?;
    dir.commit_all()?;
    let release = dir.git_answer(&["rev-parse", "HEAD"])?;
    let (code, said) = fix_start(&dir, &["card-crash", "--release", "0.1.0"])?;
    assert_eq!(code, Some(0), "{said}");
    fill_in(&dir, FIX_FOLDER, "E04")?;
    let (code, said) = run(&dir, &["epic", "start", "--approved"])?;
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD~1"])?, release);
    Ok(())
}

#[test]
fn e25_t01_c3_a_branch_with_a_commit_of_its_own_is_refused_with_its_own_base() -> io::Result<()> {
    let hotfix = released_by_devflow("fix-own-commit")?;
    let release = with_release_branch("fix-own-commit-release", Some(RED))?;
    let epic = project("epic-own-commit", PLAN)?;
    epic.name_the_committer()?;
    let release_words = ["card-crash", "--release", "0.1.0"];
    assert_eq!(fix_start(&hotfix, &["card-crash"])?.0, Some(0));
    assert_eq!(fix_start(&release, &release_words)?.0, Some(0));
    assert_eq!(run(&epic, &["epic", "start", "E02"])?.0, Some(0));
    for (dir, base) in [
        (&hotfix, "main"),
        (&release, "release/0.1.0"),
        (&epic, "develop"),
    ] {
        fs::write(dir.path().join("own.txt"), "own\n")?;
        dir.git(&["add", "own.txt"])?;
        dir.git(&["commit", "--quiet", "-m", "own"])?;
        let (code, said) = run(dir, &["epic", "start", "--approved"])?;
        assert_eq!(code, Some(1), "{base}: {said}");
        let advice = format!("`git reset --soft {base}`");
        assert!(said.contains(&advice), "{base}: {said}");
    }
    Ok(())
}

#[test]
fn e25_t01_c4_the_review_of_a_fix_names_the_changes_since_its_own_base() -> io::Result<()> {
    let dir = fix_epic("fix-review-base", &tests(&GREEN))?;
    let (code, said) = run(&dir, &["epic", "review"])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("`git diff main...HEAD`"), "{said}");
    let plan = read(&dir, "docs/plan/plan.md")?;
    let release_fix = plan.replace("fix: hotfix", "fix: release");
    change(&dir, "docs/plan/plan.md", &release_fix)?;
    let version = plan
        .split("## Release ")
        .nth(1)
        .and_then(|rest| rest.split(':').next());
    let (code, said) = run(&dir, &["epic", "review"])?;
    assert_eq!(code, Some(0), "{said}");
    let expected = format!("`git diff release/{}...HEAD`", version.unwrap_or_default());
    assert!(said.contains(&expected), "{said}");
    Ok(())
}

#[test]
fn e25_t06_c1_a_release_fix_begins_with_one_task_for_every_failure() -> io::Result<()> {
    let dir = with_release_branch("fix-one-task", Some(RED))?;
    let (code, said) = fix_start(&dir, &["qa", "--release", "0.1.0"])?;
    assert_eq!(code, Some(0), "{said}");
    let tasks = read(&dir, "docs/plan/E04-qa/tasks.md")?;
    assert_eq!(tasks.matches("\n## T").count(), 1, "{tasks}");
    let task = tasks.split("\n## T01 ").nth(1).unwrap_or_default();
    for failure in ["lint failed", "the history holds secrets"] {
        assert!(task.contains(failure), "{tasks}");
    }
    Ok(())
}

#[test]
fn e25_t06_c2_a_release_fix_says_that_its_criterion_names_the_cause() -> io::Result<()> {
    let dir = with_release_branch("fix-cause", Some(RED))?;
    let (code, said) = fix_start(&dir, &["qa", "--release", "0.1.0"])?;
    assert_eq!(code, Some(0), "{said}");
    for part in [
        "name the cause",
        "a test that carries its ID",
        "`[manual]`",
        "more than one cause",
        "split the task",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    // Nobody can approve it before a criterion is written.
    let (code, said) = run(&dir, &["epic", "check"])?;
    assert_ne!(code, Some(0), "{said}");
    assert!(said.contains("T01 has no criterion"), "{said}");
    Ok(())
}

#[test]
fn e25_t06_c3_the_approval_of_a_fix_names_the_red_test_and_fix_verify() -> io::Result<()> {
    let hotfix = released_by_devflow("fix-next-hotfix")?;
    let release = with_release_branch("fix-next-release", Some(RED))?;
    assert_eq!(fix_start(&hotfix, &["card-crash"])?.0, Some(0));
    let words = ["card-crash", "--release", "0.1.0"];
    assert_eq!(fix_start(&release, &words)?.0, Some(0));
    for dir in [&hotfix, &release] {
        fill_in(dir, FIX_FOLDER, "E04")?;
        let (code, said) = run(dir, &["epic", "start", "--approved"])?;
        assert_eq!(code, Some(0), "{said}");
        assert!(said.contains("a test that fails"), "{said}");
        assert!(said.contains("`devflow fix verify`"), "{said}");
        assert!(!said.contains("start E04-T01"), "{said}");
    }
    Ok(())
}

#[test]
fn e25_t06_c4_the_ship_of_a_release_fix_pushes_a_release_branch_that_the_host_lacks()
-> io::Result<()> {
    let dir = release_fix("fix-ship-unpushed")?;
    prove(&dir)?;
    let of_host = ["branch", "--list", "release/1.0.0"];
    dir.git(&["push", "--quiet", "origin", "--delete", "release/1.0.0"])?;
    // Nothing goes there before the answer.
    let (code, text) = fix_ship(&dir, "", "no\n")?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("pushes release/1.0.0"), "{text}");
    assert!(!text.contains("release ship"), "{text}");
    let there = crate::task_pull_request::remote(&dir, &of_host)?;
    assert_eq!(there.trim(), "");
    let (code, text) = fix_ship(&dir, "", "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(
        crate::task_pull_request::remote(&dir, &["rev-parse", "release/1.0.0"])?,
        dir.git_answer(&["rev-parse", "release/1.0.0"])?
    );
    Ok(())
}

#[test]
fn e25_t06_c5_the_full_qa_of_a_hotfix_names_fix_ship() -> io::Result<()> {
    let dir = shippable_hotfix("fix-qa-next", "")?;
    let (_, text) = fix_ship(&dir, "1.0.1", "no\n")?;
    assert!(text.contains("is verified for the code"), "{text}");
    assert!(text.contains("`devflow fix ship 1.0.1`"), "{text}");
    assert!(!text.contains("release ship"), "{text}");
    Ok(())
}

const TAG: &str = "AI-Anthropic-claude-opus-5-5";

/// The last commit of the shipped hotfix names the model of an agent.
fn name_the_agent(dir: &TempDir) -> io::Result<()> {
    let message = format!("E02: Correct the payment\n\n{TAG}");
    let hooks = "core.hooksPath=/dev/null";
    let commit = ["commit", "--quiet", "--allow-empty", "--message", &message];
    git(dir, &[&["-c", hooks][..], &commit].concat())?;
    dir.git(&["tag", "--force", "v1.0.1"])
}

/// `fix finish` as an agent runs it, with the git hooks on.
fn fix_finish_as_agent(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    let mut command = dir.devflow_command(&["fix", "finish"]);
    command.envs(gh_env(dir));
    let output = command.env("CLAUDE_CODE_CHILD_SESSION", "1").output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    Ok((output.status.code(), text))
}

#[test]
fn an_agent_finishes_a_hotfix_and_its_commits_name_the_model() -> io::Result<()> {
    for (name, diverged) in [("fix-finish-agent", false), ("fix-finish-agent-plan", true)] {
        let dir = shipped_hotfix(name, diverged)?;
        name_the_agent(&dir)?;
        let (code, text) = fix_finish_as_agent(&dir)?;
        assert_eq!(code, Some(0), "{diverged}: {text}");
        for subject in ["Set the epic to completed", "Merge develop into the hotfix"] {
            let grep = format!("--grep={subject}");
            let made = dir.git_answer(&["log", "develop", &grep, "--format=%B"])?;
            let expected = diverged || subject.starts_with("Set");
            assert_eq!(
                made.contains(TAG),
                expected,
                "{diverged}: {subject}: {made}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_hotfix_without_a_model_stops_the_agent_before_a_change() -> io::Result<()> {
    let dir = shipped_hotfix("fix-finish-untagged", false)?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let (code, text) = fix_finish_as_agent(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("names its model"), "{text}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"])?, head);
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?, "");
    // The developer goes on from there.
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn a_commit_that_fails_leaves_the_plan_as_it_was() -> io::Result<()> {
    let dir = shipped_hotfix("fix-finish-no-commit", false)?;
    dir.git(&["config", "commit.gpgsign", "true"])?;
    dir.git(&["config", "gpg.program", "false"])?;
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(2), "{text}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?, "");
    dir.git(&["config", "commit.gpgsign", "false"])?;
    let (code, text) = fix_finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

/// Writes the setting and the version file, ignores `ignored.txt`, and commits them.
pub fn with_raise_setting(dir: &TempDir, setting: &str) -> io::Result<()> {
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), setting)?;
    fs::write(dir.path().join("version.txt"), "0.1.0\n")?;
    fs::write(dir.path().join(".gitignore"), "ignored.txt\n")?;
    dir.commit_all()
}

const READS: &str = "version: cat version.txt\n";

/// As `released_by_devflow`, with the configuration on `main` as well.
fn hotfix_with(name: &str, setting: &str) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    dir.name_the_committer()?;
    with_raise_setting(&dir, setting)?;
    merge_release(&dir)?;
    Ok(dir)
}

fn raising_hotfix(name: &str, command: &str) -> io::Result<TempDir> {
    hotfix_with(name, &format!("{READS}raise_version: {command}\n"))
}

/// Starts the hotfix, fills in its plan and approves it, with the words after `--approved`.
fn approve_hotfix(dir: &TempDir, words: &[&str]) -> io::Result<(Option<i32>, String)> {
    let (code, said) = fix_start(dir, &["card-crash"])?;
    assert_eq!(code, Some(0), "{said}");
    fill_in(dir, FIX_FOLDER, "E04")?;
    run(dir, &[&["epic", "start", "--approved"], words].concat())
}

fn above_main(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["log", "--reverse", "--format=%s", "main..HEAD"])
}

const RAISES: &str =
    "echo {version} > version.txt; echo {version} > made.txt; echo x > ignored.txt";

#[test]
fn e26_t05_c1_the_approval_of_a_hotfix_raises_the_version_in_a_commit_of_its_own() -> io::Result<()>
{
    let dir = raising_hotfix("fix-raise", RAISES)?;
    let (code, said) = approve_hotfix(&dir, &[])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("raised to 0.1.1"), "{said}");
    let subjects = above_main(&dir)?;
    assert_eq!(
        subjects,
        "E04: Plan the epic\nE04: Raise the version to 0.1.1"
    );
    let changed = dir.git_answer(&["diff", "--name-only", "HEAD~1", "HEAD"])?;
    assert_eq!(changed, "made.txt\nversion.txt");
    assert_eq!(dir.git_answer(&["show", "HEAD:version.txt"])?, "0.1.1");
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?, "");
    Ok(())
}

#[test]
fn e26_t05_c1_both_commits_name_the_model_when_one_is_given() -> io::Result<()> {
    let dir = raising_hotfix("fix-raise-tag", RAISES)?;
    let (code, said) = approve_hotfix(&dir, &[TAG])?;
    assert_eq!(code, Some(0), "{said}");
    let bodies = dir.git_answer(&["log", "--format=%B", "main..HEAD"])?;
    assert_eq!(bodies.matches(TAG).count(), 2, "{bodies}");
    let second = dir.git_answer(&["log", "-1", "--format=%B"])?;
    assert!(
        second.starts_with("E04: Raise the version to 0.1.1\n\n"),
        "{second}"
    );
    Ok(())
}

/// Checks that the approval stays, everything the command did is gone, and the text helps.
fn assert_taken_back(dir: &TempDir, code: Option<i32>, said: &str) -> io::Result<()> {
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("0.1.1"), "{said}");
    assert!(said.contains("by hand"), "{said}");
    assert!(said.contains("E04: Raise the version to 0.1.1"), "{said}");
    assert!(said.contains("fix verify"), "{said}");
    assert!(said.contains("as they were before it"), "{said}");
    assert!(said.contains("It has no issue yet"), "{said}");
    assert_eq!(above_main(dir)?, "E04: Plan the epic", "{said}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?, "");
    let version = fs::read_to_string(dir.path().join("version.txt"))?;
    assert_eq!(version, "0.1.0\n");
    for left in ["made.txt", "new-folder"] {
        assert!(!dir.path().join(left).exists(), "{left}: {said}");
    }
    Ok(())
}

#[test]
fn e26_t05_c2_a_command_that_fails_leaves_the_approval_and_takes_its_changes_back() -> io::Result<()>
{
    let command = "echo {version} > version.txt; echo x > made.txt; echo boom >&2; exit 3";
    let dir = raising_hotfix("fix-raise-fails", command)?;
    let (code, said) = approve_hotfix(&dir, &[])?;
    assert!(said.contains("boom"), "{said}");
    assert_taken_back(&dir, code, &said)
}

#[test]
fn e26_t05_c2_a_wrong_number_leaves_the_approval_and_takes_its_changes_back() -> io::Result<()> {
    let dir = raising_hotfix(
        "fix-raise-wrong",
        "echo 9.9.9 > version.txt; echo x > made.txt; echo {version} > /dev/null",
    )?;
    let (code, said) = approve_hotfix(&dir, &[])?;
    assert!(said.contains("9.9.9"), "{said}");
    assert_taken_back(&dir, code, &said)
}

#[test]
fn e26_t05_c2_new_files_and_folders_of_a_failed_command_are_gone() -> io::Result<()> {
    let command = "mkdir new-folder; echo x > new-folder/in.txt; echo {version} > made.txt; exit 1";
    let dir = raising_hotfix("fix-raise-new", command)?;
    let (code, said) = approve_hotfix(&dir, &[])?;
    assert_taken_back(&dir, code, &said)
}

const TRACE: &str = "echo {version} > version.txt; echo x > trace.txt";

#[test]
fn e26_t05_c3_a_release_fix_runs_no_command() -> io::Result<()> {
    let dir = project("fix-raise-release", PLAN)?;
    dir.name_the_committer()?;
    with_raise_setting(&dir, &format!("{READS}raise_version: {TRACE}\n"))?;
    dir.git(&["branch", "release/0.1.0"])?;
    let file = dir.path().join(".git/devflow/release");
    fs::create_dir_all(&file)?;
    fs::write(file.join("0.1.0.md"), RED)?;
    let (code, said) = fix_start(&dir, &["card-crash", "--release", "0.1.0"])?;
    assert_eq!(code, Some(0), "{said}");
    fill_in(&dir, FIX_FOLDER, "E04")?;
    let (code, said) = run(&dir, &["epic", "start", "--approved"])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(!said.contains("raised"), "{said}");
    assert!(!dir.path().join("trace.txt").exists());
    let log = dir.git_answer(&["log", "--format=%s", "release/0.1.0..HEAD"])?;
    assert_eq!(log, "E04: Plan the epic");
    Ok(())
}

#[test]
fn e26_t05_c3_a_normal_epic_runs_no_command() -> io::Result<()> {
    let dir = project("fix-raise-epic", PLAN)?;
    dir.name_the_committer()?;
    with_raise_setting(&dir, &format!("{READS}raise_version: {TRACE}\n"))?;
    let (code, said) = crate::epic_start::start(&dir, &["E02"])?;
    assert_eq!(code, Some(0), "{said}");
    crate::epic_start::fill(&dir)?;
    let (code, said) = run(&dir, &["epic", "start", "--approved"])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(!said.contains("raised"), "{said}");
    assert!(!dir.path().join("trace.txt").exists());
    assert_eq!(
        dir.git_answer(&["log", "--format=%s", "develop..HEAD"])?,
        "E02: Plan the epic"
    );
    Ok(())
}

#[test]
fn e26_t05_c3_a_hotfix_without_the_setting_works_as_before_also_with_a_broken_version()
-> io::Result<()> {
    let dir = hotfix_with("fix-raise-none", "version: exit 1\n")?;
    let (code, said) = approve_hotfix(&dir, &[])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(!said.contains("raised"), "{said}");
    assert_eq!(above_main(&dir)?, "E04: Plan the epic");
    Ok(())
}

#[test]
fn e28_t02_c1_fix_verify_writes_a_row_for_each_criterion_of_the_epic() -> io::Result<()> {
    let own = "\
# E02 payment

Status: accepted (2026-12-21)

Goal: It pays.

Out of scope: refunds

## Epic criteria

- E02-C1: A card is accepted.
- E02-C2 [manual]: The payment looks right.
";
    let script = "passed e02_t01_c1_refuses\npassed e02_t01_c2_shows\npassed e02_t02_c1_pays\npassed e02_c1_a";
    let dir = fix_epic("fix-verify-own", &crate::task_verify::says(script, 0))?;
    fs::write(dir.path().join("docs/plan/E02-payment/epic.md"), own)?;
    dir.commit_all()?;
    let (code, text) = run(&dir, &["fix", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| E02-C1 [epic] | A card is accepted. | e02_c1_a | green |"));
    assert!(proof.contains("| E02-C2 [manual] | The payment looks right. |  | open |"));
    Ok(())
}
