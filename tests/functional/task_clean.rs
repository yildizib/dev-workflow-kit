//! `devflow task clean` and `devflow task next`.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_start::{EPIC, FILE, TASKS, project, run};
use crate::task_verify::{CONFIG, GREEN, change, read, started, tests};

const EPIC_BRANCH: &str = "epic/E02-payment";
const TASK: &str = "feature/E02-T01-card";

/// A project whose first task is finished; its branches are here and on the remote.
fn finished(name: &str, config: &str) -> io::Result<(TempDir, TempDir)> {
    let remote = TempDir::new(&format!("{name}-remote"))?;
    remote.git(&["init", "--quiet", "--bare"])?;
    let dir = started(name, &tests(&GREEN))?;
    let address = remote.path().display().to_string();
    dir.git(&["remote", "add", "origin", &address])?;
    if !config.is_empty() {
        change(&dir, ".devflow/config.yml", &format!("{CONFIG}{config}"))?;
    }
    // The remote has an earlier state of the task than the one that is merged.
    dir.git(&["push", "--quiet", "origin", "develop", EPIC_BRANCH, TASK])?;
    verify(&dir)?;
    let (code, text) = finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    Ok((dir, remote))
}

/// The names of all branches, here, as last fetched, and on the remote.
fn branches(dir: &TempDir, remote: &TempDir) -> io::Result<String> {
    let args = ["for-each-ref", "--format=%(refname)"];
    Ok(dir.git_answer(&args)? + "\n" + &remote.git_answer(&args)?)
}

fn clean(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    run(dir, &["task", "clean"])
}

#[test]
fn e05_t09_c1_only_what_belongs_to_the_task_is_deleted() {
    let config = "temporary:\n  - tmp/\n  - tmp/deep\n  - report.txt\n  - missing\n";
    let (dir, remote) = finished("clean-all", config).unwrap();
    // The same beginning, but no name that devflow gives.
    dir.git(&["branch", "feature/E02-T01-other"]).unwrap();
    dir.git(&["branch", "mine"]).unwrap();
    let at = |name: &str| dir.path().join(name);
    fs::create_dir_all(at("tmp/deep")).unwrap();
    fs::create_dir(at("own")).unwrap();
    fs::write(at("own/file"), "").unwrap();
    symlink(at("own"), at("tmp/link")).unwrap();
    fs::write(at("report.txt"), "").unwrap();

    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let list = format!(
        "To delete:\n  branch {TASK} on origin\n  branch {TASK}\n  tmp\n  tmp/deep\n  report.txt\n"
    );
    assert!(text.starts_with(&list), "{text}");
    assert!(text.contains("Deleted: 5 of 5"), "{text}");
    let left = branches(&dir, &remote).unwrap();
    assert!(!left.contains(TASK), "{left}");
    assert!(left.contains("refs/heads/feature/E02-T01-other"), "{left}");
    assert!(left.contains("refs/heads/mine"), "{left}");
    assert!(!at("tmp").exists() && !at("report.txt").exists());
    assert!(at("own/file").exists());

    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.starts_with("Nothing was deleted."), "{text}");
}

#[test]
fn e05_t09_c1_a_branch_with_commits_that_are_not_merged_is_kept() {
    let (dir, remote) = finished("clean-kept", "").unwrap();
    dir.git(&["checkout", "--quiet", TASK]).unwrap();
    change(&dir, "late.txt", "late\n").unwrap();
    dir.git(&["checkout", "--quiet", EPIC_BRANCH]).unwrap();
    let before = branches(&dir, &remote).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let kept = format!("  branch {TASK}: it has commits that are not merged");
    assert!(text.contains(&kept), "{text}");
    let after = branches(&dir, &remote).unwrap();
    assert!(after.contains(&format!("refs/heads/{TASK}")), "{after}");
    assert_eq!(after, before);

    // The remote got a commit that this clone does not know.
    let (dir, remote) = finished("clean-newer", "").unwrap();
    let epic = remote.git_answer(&["rev-parse", "develop"]).unwrap();
    let name = format!("refs/heads/{TASK}");
    remote.git(&["update-ref", &name, &epic]).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("it changed on origin"), "{text}");
    let left = remote.git_answer(&["rev-parse", &name]).unwrap();
    assert_eq!(left, epic);

    // It is gone there already, as after a merge in the browser.
    let (dir, remote) = finished("clean-gone", "").unwrap();
    remote.git(&["update-ref", "-d", &name]).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!branches(&dir, &remote).unwrap().contains(TASK));
}

#[test]
fn e05_t09_c1_a_path_that_is_not_temporary_is_kept() {
    let config = "temporary:\n  - .git\n  - out/file\n  - docs\n";
    let (dir, _remote) = finished("clean-paths", config).unwrap();
    let outside = TempDir::new("clean-outside").unwrap();
    fs::write(outside.path().join("file"), "").unwrap();
    symlink(outside.path(), dir.path().join("out")).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("  .git: it belongs to git\n"), "{text}");
    let out = "  out/file: it leads out of the project\n";
    assert!(text.contains(out), "{text}");
    assert!(text.contains("  docs: files in it are in git\n"), "{text}");
    assert!(outside.path().join("file").exists());
    assert!(dir.path().join(FILE).exists());
}

#[test]
fn e05_t09_c2_no_task_starts_before_the_cleanup() {
    let (dir, _remote) = finished("clean-start", "temporary:\n  - tmp/\n").unwrap();
    fs::create_dir(dir.path().join("tmp")).unwrap();
    let start = ["task", "start", "E02-T02"];
    let (code, text) = run(&dir, &start).unwrap();
    assert_eq!(code, Some(1), "{text}");
    let left = format!("branch {TASK} on origin, branch {TASK}, tmp.");
    assert!(text.contains(&left), "{text}");
    // The branch that is checked out cannot go.
    dir.git(&["checkout", "--quiet", TASK]).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    let switch = format!("git switch {EPIC_BRANCH}");
    assert!(text.contains(&switch), "{text}");
    dir.git(&["checkout", "--quiet", EPIC_BRANCH]).unwrap();

    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &start).unwrap();
    assert_eq!(code, Some(0), "{text}");
    // The files of the open task stay.
    fs::create_dir(dir.path().join("tmp")).unwrap();
    let (code, text) = clean(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(dir.path().join("tmp").exists());
}

/// What `task next` says; `status` has to end with the same line.
fn next(dir: &TempDir, code: i32) -> io::Result<String> {
    let (found, text) = run(dir, &["task", "next"])?;
    assert_eq!(found, Some(code), "{text}");
    let step = text.trim_start_matches("Next step: ");
    let step = step.trim_start_matches("devflow: ").trim_end();
    let (_, status) = run(dir, &["status"])?;
    let last = format!("\nNext step: {step}\n");
    assert!(status.ends_with(&last), "{status}\n{text}");
    Ok(step.to_owned())
}

#[test]
fn e05_t09_c3_next_and_status_name_the_same_step() {
    let (dir, _remote) = finished("next", "").unwrap();
    assert!(next(&dir, 0).unwrap().contains("`devflow task clean`"));
    clean(&dir).unwrap();
    let second = next(&dir, 0).unwrap();
    assert!(second.contains("devflow task start E02-T02`"), "{second}");
    run(&dir, &["task", "start", "E02-T02"]).unwrap();
    let open = "go on with the open task on the branch feature/E02-T02-bank.";
    assert_eq!(next(&dir, 0).unwrap(), open);
    // It is the same from every branch.
    dir.commit_all().unwrap();
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    assert_eq!(next(&dir, 0).unwrap(), open);

    let done = TASKS.replace("planned", "completed");
    let dir = project("next-close", EPIC).unwrap();
    change(&dir, FILE, &done).unwrap();
    let close = next(&dir, 0).unwrap();
    assert!(
        close.contains("every task of E02 payment is closed"),
        "{close}"
    );
    assert!(close.contains("ready to close"), "{close}");
    change(&dir, FILE, &done.replace("Goal: The bank is asked.\n", "")).unwrap();
    assert!(next(&dir, 1).unwrap().contains("T02 has no goal"));
    let epic = EPIC.replace("Status: accepted (2026-12-21)\n", "Status: draft\n");
    let dir = project("next-draft", &epic).unwrap();
    assert!(next(&dir, 1).unwrap().contains("are not approved"));

    let plan = "docs/plan/plan.md";
    let closed = read(&dir, plan).unwrap();
    change(&dir, plan, &closed.replace("in_progress", "completed")).unwrap();
    let (code, text) = run(&dir, &["task", "next"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("No epic is open"), "{text}");
}

#[test]
fn e26_t01_c3_the_cleanup_finds_the_branch_of_the_status_line() -> io::Result<()> {
    let (dir, remote) = finished("clean-old-branch", "")?;
    let old = "feature/E02-T01-Old_name";
    let own = "feature/E02-T01-card";
    dir.git(&["branch", "--move", own, old])?;
    dir.git(&["push", "--quiet", "origin", old])?;
    dir.git(&["push", "--quiet", "origin", "--delete", own])?;
    let file = dir.path().join(FILE);
    let text = fs::read_to_string(&file)?.replace(own, old);
    fs::write(&file, text)?;
    dir.commit_all()?;
    let (code, said) = clean(&dir)?;
    assert_eq!(code, Some(0), "{said}");
    let left = branches(&dir, &remote)?;
    assert!(!left.contains(old), "{left}");
    Ok(())
}
