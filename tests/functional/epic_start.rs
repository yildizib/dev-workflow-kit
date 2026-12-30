//! `devflow epic start`: from the plan on `develop` to the first commit of the epic branch.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;

pub const PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 0.1.0: first sale

Must have:
- a card can be saved

### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest

### E02 payment
status: planned | depends: E01
Goal: It pays.
Out of scope: refunds

### E03 refund
status: planned | depends: E02
Goal: It pays back.
Out of scope: disputes
";

const TASK: &str = "
## T01 card
status: planned | issue: | branch: | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A card is refused when it is not valid.
Out of scope: showing it
Documents: none
";

pub const FOLDER: &str = "docs/plan/E02-payment";
pub const TAG: &str = "AI-Vendor-model-1";

/// A project with this plan on `develop`.
pub fn project(name: &str, plan: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    fs::create_dir_all(dir.path().join("docs/plan"))?;
    fs::write(dir.path().join("docs/plan/plan.md"), plan)?;
    dir.commit_all()?;
    Ok(dir)
}

/// Runs `devflow epic start` and gives how it ended and everything it said.
pub fn start(dir: &TempDir, words: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args = [&["epic", "start"], words].concat();
    Ok(said(&dir.devflow_with_name(dir.path(), &args)?))
}

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    (output.status.code(), text)
}

/// Writes what the agent writes into the frames.
pub fn fill(dir: &TempDir) -> io::Result<()> {
    let epic = dir.path().join(FOLDER).join("epic.md");
    let text = fs::read_to_string(&epic)?;
    let heading = "## Epic criteria\n";
    fs::write(
        &epic,
        text.replace(heading, &format!("{heading}\n- E02-C1: A card is saved.\n")),
    )?;
    let tasks = dir.path().join(FOLDER).join("tasks.md");
    let text = fs::read_to_string(&tasks)?;
    fs::write(&tasks, text + TASK)
}

#[test]
fn e05_t04_c1_an_epic_does_not_start_when_something_is_missing() {
    for (name, plan, id, why) in [
        ("waits", PLAN.to_owned(), "E03", "E02 (planned)"),
        ("unknown", PLAN.to_owned(), "E09", "E09 is not in the plan"),
        (
            "draft",
            PLAN.replace("accepted (2026-12-21)", "draft"),
            "E02",
            "not approved",
        ),
        (
            "broken",
            PLAN.replace("Goal: It pays.\n", ""),
            "E02",
            "docs/plan/plan.md:15: ",
        ),
        ("closed", PLAN.to_owned(), "E01", "E01 is completed"),
    ] {
        let dir = project(&format!("epic-start-{name}"), &plan).unwrap();
        let (code, text) = start(&dir, &[id]).unwrap();
        assert_eq!(code, Some(1), "{name}: {text}");
        assert!(text.contains(why), "{name}: {text}");
        let branches = dir.git_answer(&["branch", "--format=%(refname:short)"]);
        assert_eq!(branches.unwrap(), "develop", "{name}");
        assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    }
}

#[test]
fn e05_t04_c1_an_open_epic_is_found_by_its_branch() {
    let dir = project("epic-start-open", PLAN).unwrap();
    dir.git(&["branch", "epic/E03-refund"]).unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("epic/E03-refund is not closed"), "{text}");
    // Also when only the last fetch saw it.
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.git(&["branch", "--quiet", "-D", "epic/E03-refund"])
        .unwrap();
    dir.git(&["update-ref", "refs/remotes/origin/epic/E03-refund", &head])
        .unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("epic/E03-refund is not closed"), "{text}");
    // The branch of a closed epic does not matter.
    dir.git(&["update-ref", "-d", "refs/remotes/origin/epic/E03-refund"])
        .unwrap();
    dir.git(&["branch", "epic/E01-skeleton"]).unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t04_c2_it_makes_the_branch_and_the_frames() {
    let dir = project("epic-start-frames", PLAN).unwrap();
    let develop = dir.git_answer(&["rev-parse", "develop"]).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/other"])
        .unwrap();
    fs::write(dir.path().join("only-there"), "").unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
    dir.commit_all().unwrap();

    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("`devflow epic check`"), "{text}");
    let branch = dir.git_answer(&["symbolic-ref", "--short", "HEAD"]);
    assert_eq!(branch.unwrap(), "epic/E02-payment");
    // It starts from develop, wherever it was called.
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap(), develop);
    let read = |file: &str| fs::read_to_string(dir.path().join(file)).unwrap();
    let expected = PLAN.replacen("status: planned", "status: in_progress", 1);
    assert_eq!(read("docs/plan/plan.md"), expected);
    let epic = read(&format!("{FOLDER}/epic.md"));
    assert!(epic.starts_with("# E02 payment\n\nStatus: draft\n\nGoal: It pays.\n"));
    assert!(epic.contains("\nOut of scope: refunds\n"));
    assert!(read(&format!("{FOLDER}/tasks.md")).starts_with("# E02 payment: tasks\n"));

    // The same epic does not start twice.
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
}

#[test]
fn e05_t04_c2_it_starts_from_the_newest_develop() {
    let dir = project("epic-start-newest", PLAN).unwrap();
    let old = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.git(&["remote", "add", "origin", "nowhere"]).unwrap();
    fs::write(dir.path().join("a"), "").unwrap();
    dir.commit_all().unwrap();
    let new = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let remote = "refs/remotes/origin/develop";
    dir.git(&["update-ref", remote, &new]).unwrap();
    dir.git(&["reset", "--quiet", "--hard", &old]).unwrap();
    fs::write(dir.path().join("b"), "").unwrap();
    dir.commit_all().unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("have both changed"), "{text}");
    dir.git(&["reset", "--quiet", "--hard", &old]).unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap(), new);
}

#[test]
fn e05_t04_c3_the_approved_plan_is_the_first_commit() {
    let dir = project("epic-start-approved", PLAN).unwrap();
    let (code, text) = start(&dir, &["--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not the branch of the open epic"), "{text}");
    start(&dir, &["E02"]).unwrap();
    let count = || {
        let args = ["rev-list", "--count", "develop..HEAD"];
        dir.git_answer(&args).unwrap()
    };

    // Nothing is approved while the frames are empty.
    let (code, text) = start(&dir, &["--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the epic has no criteria"), "{text}");
    assert!(text.contains("the epic has no task"), "{text}");
    fill(&dir).unwrap();
    fs::write(dir.path().join("code"), "").unwrap();
    let (code, text) = start(&dir, &["--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("Put these away first: code"), "{text}");
    fs::remove_file(dir.path().join("code")).unwrap();
    let epic = dir.path().join(FOLDER).join("epic.md");
    assert!(fs::read_to_string(&epic).unwrap().contains("Status: draft"));
    assert_eq!(count(), "0");

    let (code, text) = start(&dir, &["--approved", TAG]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(count(), "1");
    let message = dir.git_answer(&["log", "-1", "--format=%B"]).unwrap();
    assert_eq!(message, format!("E02: Plan the epic\n\n{TAG}"));
    let files = dir.git_answer(&["show", "--name-only", "--format="]);
    let expected = format!("{FOLDER}/epic.md\n{FOLDER}/tasks.md\ndocs/plan/plan.md");
    assert_eq!(files.unwrap(), expected);
    let text = fs::read_to_string(&epic).unwrap();
    assert!(text.contains("\nStatus: accepted ("), "{text}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");

    let (code, text) = start(&dir, &["--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("committed already"), "{text}");
}

#[test]
fn e05_t04_c3_a_later_commit_is_not_the_plan() {
    let dir = project("epic-start-later", PLAN).unwrap();
    start(&dir, &["E02"]).unwrap();
    fill(&dir).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = start(&dir, &["--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("git reset --soft develop"), "{text}");
}

#[test]
fn e05_t04_c3_a_stopped_commit_can_be_repeated() {
    let dir = project("epic-start-stopped", PLAN).unwrap();
    start(&dir, &["E02"]).unwrap();
    fill(&dir).unwrap();
    let approve = |words: &[&str]| {
        // The hook asks first, as it does for an agent.
        dir.asked_when_approving(
            &["epic", "start", "--approved"]
                .map(|w| w)
                .iter()
                .chain(words)
                .copied()
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
        for who in ["AUTHOR", "COMMITTER"] {
            command
                .env(format!("GIT_{who}_NAME"), "Test")
                .env(format!("GIT_{who}_EMAIL"), "test@example.com");
        }
        command.env("CLAUDE_CODE_CHILD_SESSION", "1");
        command.args(["epic", "start", "--approved"]).args(words);
        said(&command.output().unwrap())
    };
    // An agent names its model before anything is written.
    let (code, text) = approve(&[]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("AI-<vendor>-<model>"), "{text}");
    let hook = "#!/bin/sh\necho 'read it first' >&2\nexit 1\n";
    dir.script(".git/hooks/pre-commit", hook).unwrap();
    let (code, text) = approve(&[TAG]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("read it first"), "{text}");
    fs::remove_file(dir.path().join(".git/hooks/pre-commit")).unwrap();
    let (code, text) = approve(&[TAG]);
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e28_t01_c4_the_frame_of_the_epic_shows_the_form_of_a_criterion() {
    let dir = project("epic-start-form", PLAN).unwrap();
    let (code, text) = start(&dir, &["E02"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let epic = fs::read_to_string(dir.path().join(FOLDER).join("epic.md")).unwrap();
    assert!(epic.contains("'- E02-C1: ...'"), "{epic}");
    assert!(epic.contains("'- E02-C2 [manual]: ...'"), "{epic}");
}
