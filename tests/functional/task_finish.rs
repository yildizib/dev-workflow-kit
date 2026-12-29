//! `devflow task finish`: the last check of a task and its merge.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;
use crate::task_start::{FILE, TASKS, run};
use crate::task_verify::{CONFIG, GREEN, PROOF, change, read, started, started_with, tests};

const EPIC_BRANCH: &str = "epic/E02-payment";
const TAG: &str = "AI-Vendor-model-1";

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    (output.status.code(), text)
}

pub fn finish(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_with_name(dir.path(), &["task", "finish"])?;
    Ok(said(&output))
}

/// Verifies the task and commits the proof.
pub fn verify(dir: &TempDir) -> io::Result<()> {
    let (code, text) = run(dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()
}

/// Where every branch and the working copy stand.
fn state(dir: &TempDir) -> io::Result<String> {
    let refs = dir.git_answer(&["for-each-ref", "--format=%(refname) %(objectname)"])?;
    let head = dir.git_answer(&["symbolic-ref", "HEAD"])?;
    let status = dir.git_answer(&["status", "--porcelain"])?;
    Ok(format!("{refs}\n{head}\n{status}"))
}

/// The task is not finished, says why, and nothing moved.
fn assert_refused(dir: &TempDir, why: &str) -> io::Result<()> {
    let before = state(dir)?;
    let (code, text) = finish(dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(why), "{text}");
    assert_eq!(state(dir)?, before);
    Ok(())
}

#[test]
fn e05_t08_c1_nothing_is_merged_without_a_valid_proof() {
    let dir = started("finish-proof", &tests(&GREEN)).unwrap();
    assert_refused(&dir, "has no proof").unwrap();
    // The status alone is worth nothing.
    let open = read(&dir, FILE).unwrap();
    change(&dir, FILE, &open.replacen("in_progress", "verified", 1)).unwrap();
    assert_refused(&dir, "has no proof").unwrap();
    change(&dir, FILE, &open).unwrap();

    run(&dir, &["task", "verify"]).unwrap();
    assert_refused(&dir, "not committed").unwrap();
    dir.commit_all().unwrap();
    let proof = read(&dir, PROOF).unwrap();
    change(&dir, PROOF, &proof.replace("A wrong", "A")).unwrap();
    assert_refused(&dir, "not as devflow wrote it").unwrap();
    change(&dir, PROOF, &proof).unwrap();
    change(&dir, "code.sh", "echo\n").unwrap();
    assert_refused(&dir, "for other code").unwrap();

    // The results of a red run are written by devflow too.
    change(&dir, "tests.sh", &tests(&[("other", "ok")])).unwrap();
    run(&dir, &["task", "verify"]).unwrap();
    dir.commit_all().unwrap();
    assert_refused(&dir, "E02-T01-C1 is empty").unwrap();
    change(&dir, "tests.sh", &tests(&GREEN)).unwrap();
    // The tests are green, and a check after them is not.
    let config = CONFIG.replace("sh check.sh architecture", "sh -c 'exit 1'");
    change(&dir, ".devflow/config.yml", &config).unwrap();
    run(&dir, &["task", "verify"]).unwrap();
    dir.commit_all().unwrap();
    assert_refused(&dir, "in_progress and not verified").unwrap();

    // Another clone does not know who wrote the proof.
    change(&dir, ".devflow/config.yml", CONFIG).unwrap();
    verify(&dir).unwrap();
    fs::remove_dir_all(dir.path().join(".git/devflow/proofs")).unwrap();
    assert_refused(&dir, "on this computer").unwrap();
}

#[test]
fn e05_t08_c1_the_branch_has_the_newest_state_of_its_epic() {
    let dir = started("finish-behind", &tests(&GREEN)).unwrap();
    verify(&dir).unwrap();
    let task = "feature/E02-T01-card";
    dir.git(&["checkout", "--quiet", EPIC_BRANCH]).unwrap();
    change(&dir, "docs/plan/ideas.md", "An idea\n").unwrap();
    dir.git(&["checkout", "--quiet", task]).unwrap();
    assert_refused(&dir, "Take them in with `git merge").unwrap();
    let name = ["-c", "user.name=a", "-c", "user.email=a"];
    let merge = ["merge", "--quiet", "--no-edit", EPIC_BRANCH];
    dir.git(&[&name[..], &merge].concat()).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t07_c3_a_demanded_review_stops_the_task() {
    let dir = started("finish-review", &tests(&GREEN)).unwrap();
    let config = format!("{CONFIG}values:\n  task_review: required\n");
    change(&dir, ".devflow/config.yml", &config).unwrap();
    verify(&dir).unwrap();
    assert_refused(&dir, "has no review").unwrap();
    run(&dir, &["task", "review", "finding", "open", "slow"]).unwrap();
    dir.commit_all().unwrap();
    assert_refused(&dir, "open findings: slow").unwrap();
    run(&dir, &["task", "review", "finding", "debt", "slow"]).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t08_c2_only_the_developer_answers_a_manual_criterion() {
    let manual = TASKS.replace("C2 [epic]: The card", "C2 [manual]: The card");
    let dir = started_with("finish-manual", &tests(&GREEN), &manual).unwrap();
    verify(&dir).unwrap();
    // Without a terminal nobody can answer.
    assert_refused(&dir, "in a terminal of their own").unwrap();
    let before = state(&dir).unwrap();
    let args = ["task", "finish"];
    for typed in ["no\n", "y\n", "\n"] {
        let output = dir.devflow_in_terminal(&args, typed).unwrap();
        let (code, text) = said(&output);
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("C2 [manual]: The card is shown."), "{text}");
        assert!(text.contains("not answered with yes"), "{text}");
        assert_eq!(state(&dir).unwrap(), before);
    }
    let output = dir.devflow_in_terminal(&args, "yes\n").unwrap();
    let (code, text) = said(&output);
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    let row = "| E02-T01-C2 [manual] | The card is shown. | answer of the developer on ";
    let row = proof.lines().find(|line| line.starts_with(row));
    assert!(row.unwrap().ends_with(" | yes |"), "{proof}");
    let tasks = read(&dir, FILE).unwrap();
    assert!(tasks.contains("- [x] E02-T01-C2 [manual]: "), "{tasks}");
}

#[test]
fn e05_t08_c2_an_agent_cannot_answer_in_a_terminal_either() {
    let manual = TASKS.replace("C2 [epic]: The card", "C2 [manual]: The card");
    let dir = started_with("finish-agent", &tests(&GREEN), &manual).unwrap();
    verify(&dir).unwrap();
    let name = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = [
        "commit",
        "--quiet",
        "--allow-empty",
        "--no-verify",
        "-m",
        TAG,
    ];
    dir.git(&[&name[..], &commit].concat()).unwrap();
    let before = state(&dir).unwrap();
    let output = dir
        .devflow_in_terminal_as_agent(&["task", "finish"], "yes\n")
        .unwrap();
    let (code, text) = said(&output);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("only the developer answers"), "{text}");
    assert_eq!(state(&dir).unwrap(), before);
}

#[test]
fn e05_t08_c3_a_named_document_is_changed_or_has_a_reason() {
    let named = TASKS.replacen("Documents: none", "Documents: README (cards)", 1);
    let dir = started_with("finish-documents", &tests(&GREEN), &named).unwrap();
    verify(&dir).unwrap();
    assert_refused(&dir, "did not change: README (cards)").unwrap();
    let tasks = read(&dir, FILE).unwrap();
    let reason = tasks.replacen("(cards)", "(no change: it has them)", 1);
    change(&dir, FILE, &reason).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");

    let dir = started_with("finish-document", &tests(&GREEN), &named).unwrap();
    change(&dir, "README.md", "Cards\n").unwrap();
    verify(&dir).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t08_c4_the_merge_is_one_commit_and_the_status_another() {
    let dir = started("finish-merge", &tests(&GREEN)).unwrap();
    let base = dir.git_answer(&["rev-parse", EPIC_BRANCH]).unwrap();
    fs::write(dir.path().join("code.sh"), "echo\n").unwrap();
    dir.git(&["add", "--all"]).unwrap();
    let name = ["-c", "user.name=a", "-c", "user.email=a"];
    let author = "Co-Authored-By: Model <model@example.com>";
    let message = format!("E02-T01: Save a card\n\nMore.\n\n{TAG}\n{author}");
    let commit = ["commit", "--quiet", "--no-verify", "-m", &message];
    dir.git(&[&name[..], &commit].concat()).unwrap();
    verify(&dir).unwrap();
    let task = dir.git_answer(&["rev-parse", "HEAD^{tree}"]).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Next step: `devflow task clean`"), "{text}");

    let answer = |args: &[&str]| dir.git_answer(args).unwrap();
    assert_eq!(answer(&["symbolic-ref", "--short", "HEAD"]), EPIC_BRANCH);
    assert_eq!(answer(&["status", "--porcelain"]), "");
    assert_eq!(answer(&["rev-parse", "HEAD~2"]), base);
    let merged = answer(&["log", "-1", "--format=%B", "HEAD~1"]);
    assert_eq!(merged, format!("E02-T01: Save a card\n\n{TAG}\n{author}"));
    assert_eq!(answer(&["rev-parse", "HEAD~1^{tree}"]), task);
    let last = answer(&["log", "-1", "--format=%B"]);
    let expected = format!("E02: Record T01 as completed\n\n{TAG}\n{author}");
    assert_eq!(last, expected);
    let files = answer(&["diff", "--name-only", "HEAD~1", "HEAD"]);
    assert_eq!(files, FILE);
    let short = answer(&["rev-parse", "--short=7", "HEAD~1"]);
    let tasks = read(&dir, FILE).unwrap();
    let status = format!(
        "status: completed | issue: pending | branch: feature/E02-T01-card | pr: local ({short}) | \
         depends: none"
    );
    assert!(tasks.contains(&status), "{tasks}");
    // The next one can start after the cleanup.
    let (code, text) = run(&dir, &["task", "clean"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["task", "start", "E02-T02"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t08_c4_a_step_that_fails_leaves_both_branches() {
    let dir = started("finish-fails", &tests(&GREEN)).unwrap();
    verify(&dir).unwrap();
    let before = state(&dir).unwrap();
    // The first lock stops the merge, the second one the change of the branch after it.
    let locks = [
        format!(".git/refs/heads/{EPIC_BRANCH}.lock"),
        ".git/index.lock".to_owned(),
    ];
    for lock in locks {
        let lock = dir.path().join(lock);
        fs::write(&lock, "").unwrap();
        let (code, text) = finish(&dir).unwrap();
        assert_eq!(code, Some(2), "{text}");
        fs::remove_file(&lock).unwrap();
        assert_eq!(state(&dir).unwrap(), before);
    }
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t08_c1_a_secret_that_got_past_the_hooks_is_found() {
    let dir = started("finish-secret", &tests(&GREEN)).unwrap();
    // Not whole here, so that this file holds no secret.
    let key = format!(
        "key = \"ghp_{}\"
",
        "a1B2c3".repeat(6)
    );
    change(&dir, "key.txt", &key).unwrap();
    fs::remove_file(dir.path().join("key.txt")).unwrap();
    dir.commit_all().unwrap();
    verify(&dir).unwrap();
    assert_refused(&dir, "key.txt:1").unwrap();
}
