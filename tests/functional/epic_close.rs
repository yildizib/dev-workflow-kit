//! `devflow epic close`: the accepted epic goes into `develop` as one unit.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_pull_request::{GH, calls, devflow, remote};
use crate::task_start::{TASKS, run};
use crate::task_verify::{change, read, started_with, tests};

const PLAN: &str = "docs/plan/plan.md";
const GREEN: [(&str, &str); 2] = [
    ("a::e02_t01_c1_refuses", "ok"),
    ("a::e02_t01_c2_shows", "ok"),
];

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

fn accept(dir: &TempDir) -> io::Result<()> {
    let output = dir.devflow_in_terminal(&["epic", "accept"], "yes\n")?;
    assert_eq!(said(&output).0, Some(0), "{output:?}");
    dir.commit_all()
}

/// The three steps before the close, each committed.
fn proven(dir: &TempDir) -> io::Result<()> {
    let (code, text) = crate::epic_verify::verified(dir)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    accept(dir)
}

/// An epic with one task, finished and cleaned, on its branch. `develop` is where it started.
fn finished(name: &str, config: &str) -> io::Result<TempDir> {
    let one = TASKS.split("## T02").next().unwrap_or(TASKS);
    let dir = started_with(name, &tests(&GREEN), one)?;
    if !config.is_empty() {
        let text = read(&dir, ".devflow/config.yml")?;
        change(&dir, ".devflow/config.yml", &format!("{text}{config}"))?;
        let ignored = read(&dir, ".gitignore")?;
        change(
            &dir,
            ".gitignore",
            &format!("{ignored}/bin/\n/remote.git/\n"),
        )?;
    }
    verify(&dir)?;
    assert_eq!(finish(&dir)?.0, Some(0));
    assert_eq!(run(&dir, &["task", "clean"])?.0, Some(0));
    Ok(dir)
}

fn close(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    Ok(said(
        &dir.devflow_with_name(dir.path(), &["epic", "close"])?,
    ))
}

fn branches(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["for-each-ref", "--format=%(refname:short)", "refs/heads"])
}

#[test]
fn e08_t04_c1_the_epic_closes_only_for_the_code_that_was_reviewed_verified_and_accepted() {
    let dir = finished("close-gate", "").unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("`devflow epic review`, `devflow epic verify`, `devflow epic accept`"),
        "{text}"
    );
    crate::epic_verify::verified(&dir).unwrap();
    run(&dir, &["epic", "review", "clean"]).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("the developer has not accepted this code"),
        "{text}"
    );
    assert!(
        text.ends_with("`devflow epic accept`.\n") || text.contains("`devflow epic accept`."),
        "{text}"
    );
    accept(&dir).unwrap();

    // New code takes all three away.
    change(&dir, "more.sh", "echo\n").unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the proof is for other code"), "{text}");
    assert!(text.contains("the review is not complete"), "{text}");
    // Nothing was merged.
    assert!(branches(&dir).unwrap().contains("epic/E02-payment"));
    assert!(!read(&dir, PLAN).unwrap().contains("status: completed"));
}

#[test]
fn e08_t04_c2_develop_is_taken_in_and_code_that_it_brings_asks_for_the_steps_again() {
    // Documents only: nothing is asked again.
    let dir = finished("close-develop-docs", "").unwrap();
    proven(&dir).unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    change(&dir, "docs/note.md", "a note\n").unwrap();
    dir.git(&["checkout", "--quiet", "epic/E02-payment"])
        .unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(read(&dir, "docs/note.md").unwrap().contains("a note"));

    // Code: it is merged in, and the steps run again.
    let dir = finished("close-develop-code", "").unwrap();
    proven(&dir).unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    change(&dir, "hotfix.sh", "echo fix\n").unwrap();
    dir.git(&["checkout", "--quiet", "epic/E02-payment"])
        .unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("had moved and brought code"), "{text}");
    assert!(read(&dir, "hotfix.sh").unwrap().contains("fix"));
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the proof is for other code"), "{text}");
    proven(&dir).unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");

    // A conflict is taken back.
    let dir = finished("close-develop-conflict", "").unwrap();
    proven(&dir).unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    change(&dir, "tests.sh", "echo other\n").unwrap();
    dir.git(&["checkout", "--quiet", "epic/E02-payment"])
        .unwrap();
    let before = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("could not be taken into"), "{text}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap(), before);
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
}

#[test]
fn e08_t04_c3_the_status_is_the_last_commit_of_the_epic_and_touches_only_the_plan() {
    let dir = finished("close-status", "").unwrap();
    proven(&dir).unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    // develop has the merge commit; its second parent is the completed commit.
    let last = dir.git_answer(&["rev-parse", "develop^2"]).unwrap();
    let subject = dir
        .git_answer(&["log", "-1", "--format=%s", &last])
        .unwrap();
    assert_eq!(subject, "E02: Set the epic to completed");
    let files = dir
        .git_answer(&["show", "--format=", "--name-only", &last])
        .unwrap();
    assert_eq!(files, PLAN);
    assert!(
        read(&dir, PLAN)
            .unwrap()
            .contains("status: completed | depends: none")
    );
}

#[test]
fn e08_t04_c4_without_github_the_merge_is_made_here_as_a_merge_commit() {
    let dir = finished("close-local", "").unwrap();
    proven(&dir).unwrap();
    let develop = dir.git_answer(&["rev-parse", "develop"]).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("is merged into develop"), "{text}");
    assert!(text.contains("Its issue is pending"), "{text}");
    assert!(
        text.contains("The branch epic/E02-payment is deleted."),
        "{text}"
    );
    let parents = dir
        .git_answer(&["log", "-1", "--format=%P", "develop"])
        .unwrap();
    let parents: Vec<&str> = parents.split_whitespace().collect();
    assert_eq!(parents.len(), 2, "{parents:?}");
    assert_eq!(parents[0], develop);
    assert_eq!(
        dir.git_answer(&["rev-parse", &format!("{}^", parents[1])])
            .unwrap(),
        head
    );
    assert_eq!(
        dir.git_answer(&["symbolic-ref", "--short", "HEAD"])
            .unwrap(),
        "develop"
    );
    assert_eq!(branches(&dir).unwrap(), "develop");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    let (_, status) = run(&dir, &["status"]).unwrap();
    assert!(status.contains("E02 payment  completed"), "{status}");
}

#[test]
fn e08_t04_c4_with_github_a_pull_request_is_merged_with_a_merge_commit_and_the_issue_closes() {
    let dir = finished("close-github", "trackers: github\n").unwrap();
    dir.script(
        "bin/gh",
        &GH.replace("-p \"$parent\" -F -", "-p \"$parent\" -p \"$sha\" -F -"),
    )
    .unwrap();
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address]).unwrap();
    dir.git(&["remote", "add", "origin", &address]).unwrap();
    proven(&dir).unwrap();
    dir.git(&["push", "--quiet", "origin", "develop"]).unwrap();
    let epic = read(&dir, "docs/plan/E02-payment/epic.md").unwrap();
    assert!(
        !epic.contains("Issue: github"),
        "the fixture has no issue yet"
    );
    let (code, text) = devflow(&dir, "up", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("is merged into develop"), "{text}");
    let log = calls(&dir);
    assert!(
        log.contains("pr|create|--base|develop|--head|epic/E02-payment|--title|E02 payment|"),
        "{log}"
    );
    assert!(
        log.contains("pr|merge|1|--merge|--match-head-commit|"),
        "{log}"
    );
    // GitHub made the merge commit, and develop here is the same.
    let remote_develop = remote(&dir, &["rev-parse", "refs/heads/develop"]).unwrap();
    assert_eq!(
        dir.git_answer(&["rev-parse", "develop"]).unwrap(),
        remote_develop
    );
    let parents = remote(&dir, &["log", "-1", "--format=%P", &remote_develop]).unwrap();
    assert_eq!(parents.split_whitespace().count(), 2, "{parents}");
    assert!(!branches(&dir).unwrap().contains("epic/"));
    let on_remote = remote(&dir, &["for-each-ref", "--format=%(refname)", "refs/heads"]).unwrap();
    assert!(!on_remote.contains("epic/E02-payment"), "{on_remote}");
}

#[test]
fn e08_t04_c5_an_epic_that_says_completed_without_its_merge_is_reported_and_goes_on() {
    let dir = finished("close-resume", "trackers: github\n").unwrap();
    dir.script(
        "bin/gh",
        &GH.replace("-p \"$parent\" -F -", "-p \"$parent\" -p \"$sha\" -F -"),
    )
    .unwrap();
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address]).unwrap();
    dir.git(&["remote", "add", "origin", &address]).unwrap();
    proven(&dir).unwrap();
    dir.git(&["push", "--quiet", "origin", "develop"]).unwrap();
    let (code, text) = devflow(&dir, "nomerge", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("could not be merged"), "{text}");
    assert!(
        read(&dir, PLAN)
            .unwrap()
            .contains("status: completed | depends: none")
    );
    let (code, text) = run(&dir, &["status"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains(
            "E02 payment says completed, but epic/E02-payment is not merged into develop"
        ),
        "{text}"
    );
    // The same command goes on from there, and the pull request is not opened twice.
    let (code, text) = devflow(&dir, "up", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(calls(&dir).matches("pr|create|").count(), 1);
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(!text.contains("says completed, but"), "{text}");
}

/// The fixture with a remote that has `develop`, and a stand-in `gh` that answers as `mode` says.
fn with_remote(name: &str) -> io::Result<TempDir> {
    let dir = finished(name, "trackers: github\n")?;
    dir.script(
        "bin/gh",
        &GH.replace("-p \"$parent\" -F -", "-p \"$parent\" -p \"$sha\" -F -"),
    )?;
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address])?;
    dir.git(&["remote", "add", "origin", &address])?;
    proven(&dir)?;
    dir.git(&["push", "--quiet", "origin", "develop"])?;
    Ok(dir)
}

#[test]
fn e23_t01_c1_a_host_that_answers_gets_the_pull_request_and_the_merge() {
    let dir = with_remote("close-answers").unwrap();
    let (code, text) = devflow(&dir, "up", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(
        log.contains("pr|create|--base|develop|--head|epic/E02-payment|"),
        "{log}"
    );
    assert!(log.contains("pr|merge|1|--merge|"), "{log}");
    assert!(!text.contains("did not answer"), "{text}");
}

#[test]
fn e23_t01_c2_a_host_that_does_not_answer_gives_a_merge_here_and_a_pull_request_as_next_step() {
    let dir = with_remote("close-down").unwrap();
    let (code, text) = devflow(&dir, "down", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("is merged into develop"), "{text}");
    assert!(
        text.contains("GitHub did not answer, so the merge exists only here"),
        "{text}"
    );
    assert!(
        text.contains("git push origin develop:refs/heads/epic/E02-payment"),
        "{text}"
    );
    assert!(
        !text.contains("Next step: `git push origin develop`"),
        "{text}"
    );
    assert!(!calls(&dir).contains("pr|create"), "{}", calls(&dir));
}

#[test]
fn e27_t06_c3_a_proof_with_the_setup_row_is_accepted_shown_and_closed() {
    let dir = finished("close-setup-row", "setup: true\n").unwrap();
    proven(&dir).unwrap();
    let proof = read(&dir, "docs/plan/E02-payment/proofs/epic.md").unwrap();
    assert!(proof.contains("| setup | passed |"), "{proof}");
    let (code, text) = run(&dir, &["status"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = close(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e28_t01_c5_the_pull_request_of_the_epic_shows_its_criteria_with_their_ids() {
    let dir = finished("close-pr-ids", "trackers: github\n").unwrap();
    dir.script(
        "bin/gh",
        &GH.replace("-p \"$parent\" -F -", "-p \"$parent\" -p \"$sha\" -F -"),
    )
    .unwrap();
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address]).unwrap();
    dir.git(&["remote", "add", "origin", &address]).unwrap();
    let file = "docs/plan/E02-payment/epic.md";
    let epic = read(&dir, file).unwrap();
    let with = epic.replace("- A card is accepted.", "- E02-C1: A card is accepted.");
    change(&dir, file, &with).unwrap();
    // The criterion of the epic needs a test line since E28-T02.
    let green = [GREEN[0], GREEN[1], ("a::e02_c1_accepts", "ok")];
    change(&dir, "tests.sh", &tests(&green)).unwrap();
    proven(&dir).unwrap();
    dir.git(&["push", "--quiet", "origin", "develop"]).unwrap();
    let (code, text) = devflow(&dir, "up", &["epic", "close"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(
        log.contains("## Epic criteria\n\n- E02-C1: A card is accepted."),
        "{log}"
    );
}
