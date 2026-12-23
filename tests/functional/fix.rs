//! `devflow fix start`: a hotfix epic on its own branch, cut from `main`.

use std::fs;
use std::io;

use crate::epic_start::{PLAN, project};
use crate::repository::TempDir;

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
fn e13_t02_c1_a_release_fix_is_cut_from_the_release_with_a_task_for_each_failure() -> io::Result<()>
{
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
    assert!(tasks.contains("## T01 lint-failed"), "{tasks}");
    assert!(
        tasks.contains("## T02 the-history-holds-secrets"),
        "{tasks}"
    );
    assert!(tasks.contains("E04-T02-C1"), "{tasks}");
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
