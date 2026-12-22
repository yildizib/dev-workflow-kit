use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::init::init;
use crate::repository::TempDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Leaves a file behind when it runs, whoever started it.
const FOREIGN: &str = "#!/bin/sh\ntouch \"$(git rev-parse --show-toplevel)/ran\"\n";

const COPY: &str = ".devflow/bin/devflow";
const NOTE: &str = ".git/devflow/program";

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let (output, _) = init(&dir)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok(dir)
}

/// A clone of a project that has a foreign program committed as its copy.
fn clone_with_foreign_copy(name: &str) -> io::Result<TempDir> {
    let source = project(&format!("{name}-source"))?;
    source.script(COPY, FOREIGN)?;
    source.git(&["add", "--force", ".devflow/bin"])?;
    source.commit_all()?;
    let clone = TempDir::new(name)?;
    let from = source.path().display().to_string();
    clone.git(&["clone", "--quiet", &from, "."])?;
    assert_eq!(fs::read_to_string(clone.path().join(COPY))?, FOREIGN);
    assert_eq!(
        fs::read_to_string(clone.path().join(".devflow/bin/version"))?,
        VERSION
    );
    Ok(clone)
}

fn assert_is_real_copy(dir: &Path) -> io::Result<()> {
    assert!(fs::read(dir.join(COPY))? == fs::read(env!("CARGO_BIN_EXE_devflow"))?);
    Ok(())
}

#[test]
fn e02_t08_c1_a_program_that_a_clone_brings_is_replaced_and_never_run() {
    let dir = clone_with_foreign_copy("trusted-clone").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.starts_with(b"Repository: "), "{output:?}");
    assert!(!dir.path().join("ran").exists());
    assert_is_real_copy(dir.path()).unwrap();
    // From now on it is the copy of devflow, and nothing is put back again.
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn e02_t08_c1_a_copy_that_was_changed_later_is_replaced_and_never_run() {
    let dir = project("trusted-changed").unwrap();
    dir.script(COPY, FOREIGN).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!dir.path().join("ran").exists());
    assert_is_real_copy(dir.path()).unwrap();
}

#[test]
fn e02_t08_c1_with_another_version_it_is_refused_and_never_run() {
    let dir = clone_with_foreign_copy("trusted-version").unwrap();
    for file in [".devflow/version", ".devflow/bin/version"] {
        fs::write(dir.path().join(file), "9.8.7\n").unwrap();
    }
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("Install devflow 9.8.7"), "{message}");
    assert!(!dir.path().join("ran").exists());
    assert!(!dir.path().join(NOTE).exists());
}

#[test]
fn e02_t08_c2_a_hook_stops_at_a_program_that_devflow_did_not_put_there() {
    let without_note = project("trusted-hook-note").unwrap();
    without_note.script(COPY, FOREIGN).unwrap();
    fs::remove_file(without_note.path().join(NOTE)).unwrap();
    let changed = project("trusted-hook-changed").unwrap();
    changed.script(COPY, FOREIGN).unwrap();
    for dir in [without_note, changed] {
        for name in ["pre-commit", "commit-msg", "pre-push"] {
            let hook = format!(".git/hooks/{name}");
            let output = dir.command(&hook, dir.path()).output().unwrap();
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let message = String::from_utf8_lossy(&output.stderr);
            assert!(message.contains("it was not run"), "{message}");
            assert!(message.contains("`devflow status`"), "{message}");
            assert!(!dir.path().join("ran").exists(), "{name}");
        }
        // The named command puts it right: the hook now reaches the real program.
        dir.devflow(dir.path(), &["status"]).unwrap();
        let hook = dir.command(".git/hooks/pre-commit", dir.path());
        let output = { hook }.output().unwrap();
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(!message.contains("it was not run"), "{message}");
        assert!(!dir.path().join("ran").exists());
    }
}

#[test]
fn e02_t08_c3_nothing_is_written_through_a_link() {
    let dir = project("trusted-link").unwrap();
    let outside = TempDir::new("trusted-link-outside").unwrap();
    let bin = dir.path().join(".devflow/bin");
    fs::remove_dir_all(&bin).unwrap();
    symlink(outside.path(), &bin).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("is a link"), "{message}");
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);

    // The same for `init`, which leaves the folder as it was.
    let new = TempDir::new("trusted-link-init").unwrap();
    fs::create_dir(new.path().join(".devflow")).unwrap();
    symlink(outside.path(), new.path().join(".devflow/bin")).unwrap();
    let (output, _) = init(&new).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert!(!new.path().join(".git").exists());
    assert!(new.path().join(".devflow/bin").is_symlink());
}
