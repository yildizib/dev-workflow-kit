use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::repository::TempDir;

pub const COMMITTED: &str = "\
.devflow/config.yml
.devflow/version
.gitignore
AGENTS.md
CLAUDE.md
docs/architecture/adr/.gitkeep
docs/brainstorm/.gitkeep
docs/plan/.gitkeep";

pub fn init(dir: &TempDir) -> io::Result<(Output, String)> {
    let output = dir.devflow_with_name(dir.path(), &["init"])?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output, text))
}

/// Every file below `dir` with its content, without `.git`.
pub fn files(dir: &Path) -> io::Result<BTreeMap<PathBuf, Vec<u8>>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.ends_with(".git") {
            continue;
        }
        if path.is_dir() {
            found.insert(path.clone(), Vec::new());
            found.extend(files(&path)?);
        } else {
            found.insert(path.clone(), fs::read(&path)?);
        }
    }
    Ok(found)
}

/// The branch has one commit, without a file and without a history in common with the code.
pub fn assert_empty_branch(dir: &TempDir, branch: &str) -> io::Result<()> {
    assert_eq!(dir.git_answer(&["rev-list", "--count", branch])?, "1");
    assert_eq!(
        dir.git_answer(&["ls-tree", "-r", "--name-only", branch])?,
        ""
    );
    Ok(())
}

fn assert_new_project(dir: &TempDir) -> io::Result<()> {
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let list = ["for-each-ref", "--format=%(refname) %(objectname)"];
    let pages = dir.git_answer(&["rev-parse", "gh-pages"])?;
    let expected = [("develop", &head), ("gh-pages", &pages), ("main", &head)]
        .map(|(name, commit)| format!("refs/heads/{name} {commit}"));
    assert_empty_branch(dir, "gh-pages")?;
    assert_eq!(dir.git_answer(&list)?, expected.join("\n"));
    assert_eq!(dir.git_answer(&["branch", "--show-current"])?, "develop");
    assert_eq!(dir.git_answer(&["rev-list", "--count", "HEAD"])?, "1");
    let committed = dir.git_answer(&["ls-tree", "-r", "--name-only", "HEAD"])?;
    assert_eq!(committed, COMMITTED);
    Ok(())
}

#[test]
fn e02_t04_c1_a_folder_without_a_repository_becomes_a_project() {
    let dir = TempDir::new("init-folder").unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_new_project(&dir).unwrap();
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
}

#[test]
fn e02_t04_c1_a_repository_without_commits_becomes_a_project() {
    let dir = TempDir::new("init-no-commits").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=master"])
        .unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_new_project(&dir).unwrap();
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
}

#[test]
fn e02_t04_c2_files_of_the_developer_are_not_committed() {
    let dir = TempDir::new("init-own-files").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    for file in ["staged.txt", "docs/notes.txt"] {
        fs::write(dir.path().join(file), "mine").unwrap();
    }
    dir.git(&["add", "staged.txt"]).unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_new_project(&dir).unwrap();
    let status = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert_eq!(status, "A  staged.txt\n?? docs/notes.txt");
}

#[test]
fn e02_t04_c2_the_new_project_has_only_its_check_commands_to_fill_in() {
    let dir = TempDir::new("init-setup-check").unwrap();
    init(&dir).unwrap();
    let version = fs::read_to_string(dir.path().join(".devflow/version")).unwrap();
    assert_eq!(version, concat!(env!("CARGO_PKG_VERSION"), "\n"));
    let output = dir.devflow(dir.path(), &["setup", "check"]).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(text.matches("passed\n").count(), 3, "{text}");
    assert_eq!(text.matches("  empty\n").count(), 12, "{text}");
    assert!(
        !text.contains("  failed") && !text.contains("  missing"),
        "{text}"
    );
}

#[test]
fn e27_t03_c5_init_writes_the_list_run_with_a_comment_and_the_file_is_read() {
    let dir = TempDir::new("init-run").unwrap();
    init(&dir).unwrap();
    let text = fs::read_to_string(dir.path().join(".devflow/config.yml")).unwrap();
    let (before, _) = text.split_once("\nrun:\n").unwrap();
    let comment = before.rsplit("\n\n").next().unwrap().replace("\n# ", " ");
    assert!(
        comment.contains("the agent runs without a question"),
        "{comment}"
    );
    assert!(comment.contains("Only the developer changes"), "{comment}");
    let output = dir.devflow(dir.path(), &["setup", "check"]).unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(!said.contains("config.yml:"), "{said}");
    assert!(!said.contains("run list"), "{said}");
}

#[test]
fn e02_t04_c3_nothing_is_pushed_and_the_first_push_is_named() {
    let dir = TempDir::new("init-remote").unwrap();
    let remote = TempDir::new("init-remote-bare").unwrap();
    remote.git(&["init", "--quiet", "--bare"]).unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let address = remote.path().display().to_string();
    dir.git(&["remote", "add", "origin", &address]).unwrap();
    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(remote.git_answer(&["for-each-ref"]).unwrap(), "");
    let push = "git push --set-upstream origin main develop gh-pages";
    assert!(text.contains(push), "{text}");
    assert!(text.contains("devflow setup check"), "{text}");
    // The command that is named works.
    dir.git(&push.split(' ').skip(1).collect::<Vec<_>>())
        .unwrap();
    let pushed = remote.git_answer(&["for-each-ref"]).unwrap();
    assert_eq!(pushed.lines().count(), 3);
}

#[test]
fn e02_t04_c3_without_a_remote_no_push_is_named() {
    let dir = TempDir::new("init-no-remote").unwrap();
    let (_, text) = init(&dir).unwrap();
    assert!(text.contains("Next steps"), "{text}");
    assert!(!text.contains("git push"), "{text}");
}

#[test]
fn e02_t04_c4_without_a_name_for_commits_nothing_is_changed() {
    let dir = TempDir::new("init-no-name").unwrap();
    let output = dir.devflow(dir.path(), &["init"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("git config --global user.name"),
        "{message}"
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn e02_t04_c4_a_file_that_would_be_overwritten_is_named_and_kept() {
    let dir = TempDir::new("init-exists").unwrap();
    fs::write(dir.path().join("AGENTS.md"), "mine").unwrap();
    let before = files(dir.path()).unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("writes there: AGENTS.md."), "{message}");
    assert_eq!(files(dir.path()).unwrap(), before);
    assert!(!dir.path().join(".git").exists());
}

#[test]
fn e02_t04_c4_when_a_file_cannot_be_written_everything_is_taken_back() {
    let dir = TempDir::new("init-not-written").unwrap();
    // `docs` is a file, so no folder can be made there.
    fs::write(dir.path().join("docs"), "mine").unwrap();
    let before = files(dir.path()).unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("could not be written"), "{message}");
    assert_eq!(files(dir.path()).unwrap(), before);
    assert!(!dir.path().join(".git").exists());
}

#[test]
fn e02_t04_c4_when_the_commit_is_refused_everything_is_taken_back() {
    let dir = TempDir::new("init-commit-refused").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=mine"])
        .unwrap();
    fs::write(dir.path().join("staged.txt"), "mine").unwrap();
    dir.git(&["add", "staged.txt"]).unwrap();
    let refuse = "#!/bin/sh\necho no commits today >&2\nexit 1\n";
    dir.script(".git/hooks/pre-commit", refuse).unwrap();
    let before = files(dir.path()).unwrap();

    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("no commits today"), "{message}");
    assert_eq!(files(dir.path()).unwrap(), before);
    assert_eq!(dir.git_answer(&["for-each-ref"]).unwrap(), "");
    assert_eq!(
        dir.git_answer(&["symbolic-ref", "HEAD"]).unwrap(),
        "refs/heads/mine"
    );
    let status = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert_eq!(status, "A  staged.txt");
}

#[test]
fn a_folder_inside_another_repository_is_refused() {
    let dir = TempDir::new("init-inside").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let below = dir.path().join("below");
    fs::create_dir(&below).unwrap();
    let output = dir.devflow_with_name(&below, &["init"]).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("belongs to the repository"), "{message}");
    assert_eq!(fs::read_dir(&below).unwrap().count(), 0);
}

#[test]
fn a_second_init_changes_nothing() {
    let dir = TempDir::new("init-twice").unwrap();
    init(&dir).unwrap();
    let before = files(dir.path()).unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(files(dir.path()).unwrap(), before);
    assert_new_project(&dir).unwrap();
}

#[test]
fn a_hook_stops_without_the_program_and_calls_it_when_it_is_there() {
    let dir = TempDir::new("init-hook").unwrap();
    init(&dir).unwrap();
    fs::remove_dir_all(dir.path().join(".devflow/bin")).unwrap();
    let hook = || {
        Command::new(".git/hooks/commit-msg")
            .arg("a file")
            .current_dir(dir.path())
            .output()
    };
    let output = hook().unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("nothing could be checked"), "{message}");

    let program = "#!/bin/sh\nprintf '%s|' \"$@\"\nexit 7\n";
    dir.trusted_copy(program).unwrap();
    let output = hook().unwrap();
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(output.stdout, b"hook|commit-msg|a file|");
}
