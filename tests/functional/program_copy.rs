use std::fs;
use std::io;

use crate::init::init;
use crate::repository::TempDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Stands in for the copy: it shows that it ran, and with what.
const STAND_IN: &str = "#!/bin/sh\necho \"copy: $*\"\necho \"in $(pwd -P)\" >&2\nexit 7\n";

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let (output, _) = init(&dir)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok(dir)
}

#[test]
fn e02_t06_c1_init_puts_a_copy_that_git_ignores() {
    let new = project("copy-new").unwrap();
    let existing = TempDir::new("copy-existing").unwrap();
    existing.git(&["init", "--quiet"]).unwrap();
    fs::write(existing.path().join("code.txt"), "").unwrap();
    existing.commit_all().unwrap();
    init(&existing).unwrap();
    for dir in [new, existing] {
        let copy = fs::read(dir.path().join(".devflow/bin/devflow")).unwrap();
        assert!(copy == fs::read(env!("CARGO_BIN_EXE_devflow")).unwrap());
        for file in [".devflow/version", ".devflow/bin/version"] {
            let version = fs::read_to_string(dir.path().join(file)).unwrap();
            assert_eq!(version.trim(), VERSION, "{file}");
        }
        // Also on a branch without the `.gitignore` of devflow.
        for branch in ["develop", "gh-pages"] {
            dir.git(&["checkout", "--quiet", branch]).unwrap();
            assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
            assert!(dir.path().join(".devflow/bin/devflow").exists());
        }
    }
}

#[test]
fn e02_t06_c2_the_installed_program_hands_over_to_the_copy() {
    let dir = project("copy-handover").unwrap();
    dir.trusted_copy(STAND_IN).unwrap();
    let below = dir.path().join("docs");
    let output = dir.devflow(&below, &["any", "a b", "--c"]).unwrap();
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(output.stdout, b"copy: any a b --c\n");
    let folder = format!("in {}\n", below.display());
    assert_eq!(String::from_utf8_lossy(&output.stderr), folder);
}

#[test]
fn e02_t06_c2_the_real_copy_runs_and_does_not_hand_over_again() {
    let dir = project("copy-real").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(output.stdout.starts_with(b"Repository: "), "{output:?}");
}

#[test]
fn e02_t06_c3_a_missing_or_old_copy_is_put_back() {
    let dir = project("copy-missing").unwrap();
    let bin = dir.path().join(".devflow/bin");
    for is_old in [false, true] {
        if is_old {
            dir.trusted_copy(STAND_IN).unwrap();
            fs::write(bin.join("version"), "0.0.1").unwrap();
        } else {
            fs::remove_dir_all(&bin).unwrap();
        }
        let output = dir.devflow(dir.path(), &["status"]).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(output.stdout.starts_with(b"Repository: "), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains("back into this project"), "{message}");
        let copy = fs::read(bin.join("devflow")).unwrap();
        assert!(copy == fs::read(env!("CARGO_BIN_EXE_devflow")).unwrap());
        assert_eq!(fs::read_dir(&bin).unwrap().count(), 3);
    }
}

#[test]
fn e02_t06_c3_another_version_is_refused_with_both_numbers() {
    let dir = project("copy-other-version").unwrap();
    let bin = dir.path().join(".devflow/bin");
    fs::write(dir.path().join(".devflow/version"), "9.8.7\n").unwrap();
    for is_missing in [false, true] {
        if is_missing {
            fs::remove_dir_all(&bin).unwrap();
        }
        let output = dir.devflow(dir.path(), &["status"]).unwrap();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains("9.8.7"), "{message}");
        assert!(message.contains(VERSION), "{message}");
        assert_eq!(bin.exists(), !is_missing);
    }
    fs::write(dir.path().join(".devflow/version"), "\n").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    // What is about the installed program itself still works.
    let output = dir.devflow(dir.path(), &["--version"]).unwrap();
    assert_eq!(output.stdout, format!("devflow {VERSION}\n").as_bytes());
}

#[test]
fn e02_t06_c4_a_worktree_uses_the_copy_of_the_main_working_copy() {
    let dir = project("copy-worktree").unwrap();
    let other = TempDir::new("copy-worktree-other").unwrap();
    let tree = other.path().join("tree");
    let path = tree.display().to_string();
    dir.git(&["worktree", "add", "--quiet", "-b", "other", &path])
        .unwrap();
    dir.trusted_copy(STAND_IN).unwrap();
    let output = dir.devflow(&tree, &["status"]).unwrap();
    assert_eq!(output.stdout, b"copy: status\n", "{output:?}");
    // The git hook finds the same one.
    let output = dir
        .command("git", &tree)
        .args(["hook", "run", "pre-push", "--"])
        .arg("origin")
        .output()
        .unwrap();
    // git shows what a hook writes as messages.
    let expected = b"copy: hook pre-push origin\n";
    assert!(output.stderr.starts_with(expected), "{output:?}");

    fs::remove_dir_all(dir.path().join(".devflow/bin")).unwrap();
    let output = dir.devflow(&tree, &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(dir.path().join(".devflow/bin/devflow").exists());
    assert!(!tree.join(".devflow/bin").exists());
}

#[test]
fn the_switch_runs_the_program_that_was_called() {
    let dir = project("copy-switch").unwrap();
    dir.trusted_copy(STAND_IN).unwrap();
    let output = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .env("DEVFLOW_HANDOVER", "off")
        .arg("status")
        .output()
        .unwrap();
    assert!(output.stdout.starts_with(b"Repository: "), "{output:?}");
}
