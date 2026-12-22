//! That git reaches devflow, and the hooks of the project too.

use std::fs;
use std::io;
use std::path::Path;

use crate::hook_branches::{assert_stopped, git, project};
use crate::init::{files, init};
use crate::repository::TempDir;

const STOPPED: &str = "changes only by a merged pull request";

/// A commit in `tree` is refused by devflow.
fn assert_guarded(dir: &TempDir, tree: &Path) -> io::Result<()> {
    let output = dir
        .command("git", tree)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["commit", "--quiet", "--allow-empty", "--message=x"])
        .output()?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("devflow: "), "{message}");
    Ok(())
}

/// The lines that a message says to add to the hook `name`.
fn lines_for(text: &str, name: &str) -> String {
    let start = format!("    # {name}\n");
    let lines = text.split_once(&start).map_or("", |(_, rest)| rest).lines();
    lines
        .map_while(|line| line.strip_prefix("    "))
        .take_while(|line| !line.starts_with('#'))
        .map(|line| format!("{line}\n"))
        .collect()
}

#[test]
fn e03_t07_c1_after_init_git_calls_the_hooks() {
    let new = TempDir::new("hooks-new").unwrap();
    let (output, text) = init(&new).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(text.contains("Git hooks: switched on\n"), "{text}");
    assert_guarded(&new, new.path()).unwrap();

    let old = TempDir::new("hooks-existing").unwrap();
    old.git(&["init", "--quiet", "--initial-branch=main"])
        .unwrap();
    fs::write(old.path().join("code.txt"), "code").unwrap();
    old.commit_all().unwrap();
    // The second time the hooks of the first one are there, which must not stop it.
    for _ in 0..2 {
        let (output, text) = init(&old).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(text.contains("Git hooks: switched on\n"), "{text}");
        old.git(&["checkout", "--quiet", "main"]).unwrap();
        assert_guarded(&old, old.path()).unwrap();
        old.git(&["branch", "--quiet", "-D", "kit/devflow-install"])
            .unwrap();
    }
}

#[test]
fn e03_t07_c1_the_first_command_in_a_clone_switches_the_hooks_on() {
    let dir = project("hooks-origin").unwrap();
    let clone = TempDir::new("hooks-clone").unwrap();
    let origin = dir.path().display().to_string();
    clone.git(&["clone", "--quiet", &origin, "."]).unwrap();
    let output = clone.devflow(clone.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("git hooks: switched on"), "{message}");
    assert_guarded(&clone, clone.path()).unwrap();

    // One that got lost later comes back too, and nobody has to hear about it.
    fs::remove_dir_all(clone.path().join(".git/hooks")).unwrap();
    fs::remove_file(clone.path().join(".git/devflow/hook")).unwrap();
    let output = clone.devflow(clone.path(), &["status"]).unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_guarded(&clone, clone.path()).unwrap();
}

#[test]
fn e03_t07_c2_branches_without_the_kit_and_worktrees_are_guarded() {
    let dir = project("hooks-everywhere").unwrap();
    let other = TempDir::new("hooks-worktree").unwrap();
    let tree = other.path().join("tree");
    let path = tree.display().to_string();
    dir.git(&["worktree", "add", "--quiet", &path, "gh-pages"])
        .unwrap();
    assert!(!tree.join(".devflow").exists());
    assert_guarded(&dir, &tree).unwrap();
    dir.git(&["worktree", "remove", &path]).unwrap();

    dir.git(&["checkout", "--quiet", "gh-pages"]).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = git(&dir, &["commit", "--allow-empty", "--message=x"]).unwrap();
    assert_stopped(&dir, &output, "pages/<topic>", &head).unwrap();
}

#[test]
fn e03_t07_c3_a_hook_of_the_project_stays_and_is_named() {
    let dir = TempDir::new("hooks-own").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    // The hook for the push reads its input, as the one of git-lfs does.
    let own = "#!/bin/sh\necho own >> \"$(git rev-parse --git-dir)/own\"\n";
    let own_push = "#!/bin/sh\ncat > .git/pushed\n";
    dir.script(".git/hooks/pre-commit", own).unwrap();
    dir.script(".git/hooks/pre-push", own_push).unwrap();
    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let expected = "Git hooks: switched off for pre-commit, pre-push. devflow does not change";
    assert!(text.contains(expected), "{text}");
    let read = |name: &str| fs::read_to_string(dir.path().join(".git/hooks").join(name));
    assert_eq!(read("pre-commit").unwrap(), own);
    assert_eq!(read("pre-push").unwrap(), own_push);
    assert!(read("commit-msg").unwrap().contains("devflow"));

    // With the lines from the message both run.
    for (name, own) in [("pre-commit", own), ("pre-push", own_push)] {
        let lines = lines_for(&text, name);
        let (first, rest) = own.split_once('\n').unwrap();
        dir.script(
            &format!(".git/hooks/{name}"),
            &format!("{first}\n{lines}{rest}"),
        )
        .unwrap();
    }
    let output = dir.devflow(dir.path(), &["setup", "check"]).unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("git hooks        switched on\n"), "{text}");
    assert_guarded(&dir, dir.path()).unwrap();

    let remote = TempDir::new("hooks-own-remote").unwrap();
    remote.git(&["init", "--quiet", "--bare"]).unwrap();
    let address = remote.path().display().to_string();
    dir.git(&["push", "--quiet", &address, "develop"]).unwrap();
    let pushed = fs::read_to_string(dir.path().join(".git/pushed")).unwrap();
    assert!(
        pushed.starts_with("refs/heads/develop ") && pushed.lines().count() == 1,
        "{pushed}"
    );
    let output = git(&dir, &["push", "--quiet", &address, ":develop"]).unwrap();
    let message = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{message}");
    assert!(message.contains(STOPPED), "{message}");
}

#[test]
fn e03_t07_c3_a_folder_of_hooks_that_the_project_chose_is_kept() {
    let dir = TempDir::new("hooks-folder").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    dir.git(&["config", "core.hooksPath", ".githooks"]).unwrap();
    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(text.contains("sends git to .githooks"), "{text}");
    assert!(!dir.path().join(".githooks").exists());
    let setting = dir.git_answer(&["config", "core.hooksPath"]).unwrap();
    assert_eq!(setting, ".githooks");
    // Both ways out that the message names.
    let hook = format!("#!/bin/sh\n{}", lines_for(&text, "pre-commit"));
    dir.script(".githooks/pre-commit", &hook).unwrap();
    assert_guarded(&dir, dir.path()).unwrap();
    dir.git(&["config", "--unset", "core.hooksPath"]).unwrap();
    assert_guarded(&dir, dir.path()).unwrap();
}

#[test]
fn e03_t07_c3_nothing_is_written_through_a_link_to_a_folder_of_hooks() {
    let dir = TempDir::new("hooks-link").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let hooks = dir.path().join(".git/hooks");
    let _ = fs::remove_dir_all(&hooks);
    let shared = TempDir::new("hooks-link-shared").unwrap();
    std::os::unix::fs::symlink(shared.path(), &hooks).unwrap();
    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(text.contains("switched off for pre-commit"), "{text}");
    assert_eq!(files(shared.path()).unwrap().len(), 0);
}
