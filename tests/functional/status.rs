use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::SystemTime;

use crate::repository::TempDir;

fn assert_shows(output: &Output, root: &Path, branch: &str) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let start = format!("Repository: {}\nBranch: {branch}\n", root.display());
    assert!(text.starts_with(&start), "{text}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn e01_t06_c1_root_and_branch_are_found_from_a_subfolder() {
    let dir = TempDir::new("subfolder").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=feature/E03-T02-card"])
        .unwrap();
    let below = dir.path().join("src/deep");
    fs::create_dir_all(&below).unwrap();
    let output = dir.devflow(&below, &["status"]).unwrap();
    assert_shows(&output, dir.path(), "feature/E03-T02-card");
}

#[test]
fn e01_t06_c2_a_path_with_spaces_and_non_ascii_characters_works() {
    let dir = TempDir::new("çalışma klasörü 日本").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=işler"])
        .unwrap();
    let below = dir.path().join("alt klasör");
    fs::create_dir(&below).unwrap();
    let output = dir.devflow(&below, &["status"]).unwrap();
    assert_shows(&output, dir.path(), "işler");
}

#[test]
fn e01_t06_c3_outside_a_repository_it_exits_with_2_and_says_why() {
    let dir = TempDir::new("outside").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8_lossy(&output.stderr);
    let place = format!("no usable git repository in '{}'", dir.path().display());
    assert!(message.contains(&place), "{message}");
}

#[test]
fn a_detached_head_has_no_branch() {
    let dir = TempDir::new("detached").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let commit = ["commit", "--quiet", "--allow-empty", "-m", "first"];
    dir.git(&[name.as_slice(), commit.as_slice()].concat())
        .unwrap();
    dir.git(&["checkout", "--quiet", "--detach"]).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_shows(&output, dir.path(), "none (detached HEAD)");
}

const PLAN: &str = "\
# Plan

## Release 0.1.0: first sale

Must have:
- a card can be saved

### E01 skeleton
status: completed | depends: none
Goal: It starts.

### E02 payment
status: in_progress | depends: E01
Goal: It pays.

## Release 0.2.0: refunds

### E03 refund
status: planned | depends: E02
Goal: It pays back.
";

const TASKS: &str = "\
# E02 payment: tasks

## T01 card-storage
status: completed | issue: | branch: | pr: | depends: none
- [x] E02-T01-C1: A card is saved.

## T02 card-form
status: in_progress | issue: | branch: | pr: | depends: T01
- [ ] E02-T02-C1: A card is typed in.
";

/// A repository on `epic/E02-payment`, with the plan and the tasks above.
fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=epic/E02-payment"])?;
    fs::create_dir_all(dir.path().join("docs/plan/E02-payment"))?;
    fs::write(dir.path().join("docs/plan/plan.md"), PLAN)?;
    fs::write(dir.path().join("docs/plan/E02-payment/tasks.md"), TASKS)?;
    Ok(dir)
}

/// Every file and folder below `dir`, also in `.git`, with its content and time of change.
fn snapshot(dir: &Path) -> io::Result<BTreeMap<PathBuf, (SystemTime, Vec<u8>)>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let content = if path.is_dir() {
            found.extend(snapshot(&path)?);
            Vec::new()
        } else {
            fs::read(&path)?
        };
        found.insert(path.clone(), (fs::metadata(&path)?.modified()?, content));
    }
    Ok(found)
}

#[test]
fn e01_t07_c1_shows_branch_releases_epics_and_the_tasks_of_the_open_epic() {
    let dir = project("plan").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let expected = "\
Branch: epic/E02-payment

Release 0.1.0: first sale
  E01 skeleton  completed
  E02 payment   in_progress

Release 0.2.0: refunds
  E03 refund  planned

Tasks of E02 payment
  T01 card-storage  completed
  T02 card-form     in_progress
";
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("Repository: {}\n{expected}", dir.path().display())
    );
}

#[test]
fn e01_t07_c2_without_a_plan_it_says_so_and_names_the_next_step() {
    let dir = TempDir::new("no-plan").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("No plan yet"), "{text}");
    assert!(
        text.contains("Next step: `devflow product start`"),
        "{text}"
    );
    assert!(text.contains("docs/plan/plan.md"), "{text}");
}

#[test]
fn e01_t07_c3_no_file_is_changed() {
    let dir = project("unchanged").unwrap();
    let before = snapshot(dir.path()).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(before.len() > 5);
    assert!(snapshot(dir.path()).unwrap() == before, "a file changed");
}

#[test]
fn a_broken_plan_or_task_file_is_named_with_its_line() {
    for (name, file, text, from, to, place) in [
        (
            "bad-plan",
            "docs/plan/plan.md",
            PLAN,
            "planned",
            "later",
            "docs/plan/plan.md:19: ",
        ),
        (
            "bad-tasks",
            "docs/plan/E02-payment/tasks.md",
            TASKS,
            "E02-T02-C1",
            "E02-T01-C1",
            "docs/plan/E02-payment/tasks.md:9: ",
        ),
    ] {
        let dir = project(name).unwrap();
        fs::write(dir.path().join(file), text.replace(from, to)).unwrap();
        let output = dir.devflow(dir.path(), &["status"]).unwrap();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(place), "{message}");
    }
}

#[test]
fn an_unreadable_plan_is_an_error_and_not_a_missing_plan() {
    let dir = project("unreadable").unwrap();
    fs::write(dir.path().join("docs/plan/plan.md"), [0xff, 0xfe]).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("could not be read"), "{message}");
}

#[test]
fn an_open_epic_without_tasks_is_shown() {
    let dir = project("no-tasks").unwrap();
    fs::remove_file(dir.path().join("docs/plan/E02-payment/tasks.md")).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("none yet: docs/plan/E02-payment/tasks.md"),
        "{text}"
    );
}
