use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};

use crate::init::{COMMITTED, assert_empty_branch, files, init};
use crate::repository::TempDir;

const INSTALL: &str = "kit/devflow-install";

/// A project with code and one commit on `branch`.
fn project(name: &str, branch: &str, files: &[(&str, &str)]) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", &format!("--initial-branch={branch}")])?;
    fs::write(dir.path().join("code.txt"), "code\n")?;
    for (file, text) in files {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap_or(dir.path()))?;
        fs::write(path, text)?;
    }
    dir.commit_all()?;
    Ok(dir)
}

/// The branch that is checked out, and every branch with its commit.
fn branches(dir: &TempDir) -> io::Result<(String, String)> {
    let list = ["for-each-ref", "--format=%(refname) %(objectname)"];
    let head = dir.git_answer(&["branch", "--show-current"])?;
    Ok((head, dir.git_answer(&list)?))
}

/// Runs `init`, which must refuse with `expected` and change nothing.
fn assert_refused(dir: &TempDir, expected: &str) -> io::Result<()> {
    let status = ["status", "--porcelain", "--ignored"];
    let before = (branches(dir)?, files(dir.path())?, dir.git_answer(&status)?);
    let (output, _) = init(dir)?;
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(expected), "{message}");
    let after = (branches(dir)?, files(dir.path())?, dir.git_answer(&status)?);
    assert!(before == after, "changed: {before:?} {after:?}");
    Ok(())
}

#[test]
fn e02_t05_c1_the_install_is_one_commit_on_its_own_branch() {
    let dir = project("existing-master", "master", &[]).unwrap();
    let first = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    assert_eq!(branches(&dir).unwrap().0, INSTALL);
    for branch in ["master", "main", "develop"] {
        let commit = dir.git_answer(&["rev-parse", branch]).unwrap();
        assert_eq!(commit, first, "{branch}");
        assert_eq!(
            text.contains(&format!("{branch}, from master")),
            branch != "master"
        );
    }
    assert_empty_branch(&dir, "gh-pages").unwrap();
    assert!(text.contains("gh-pages, empty"), "{text}");
    let new = dir
        .git_answer(&["diff", "--name-only", "develop", INSTALL])
        .unwrap();
    assert_eq!(new, COMMITTED);
    let count = ["rev-list", "--count", "develop..kit/devflow-install"];
    assert_eq!(dir.git_answer(&count).unwrap(), "1");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    assert!(
        text.contains("merge kit/devflow-install into develop"),
        "{text}"
    );
    assert!(!text.contains("git push"), "{text}");
}

#[test]
fn e02_t05_c1_branches_that_exist_stay_and_the_pull_request_is_named() {
    let dir = project("existing-remote", "main", &[]).unwrap();
    let remote = TempDir::new("existing-remote-bare").unwrap();
    remote.git(&["init", "--quiet", "--bare"]).unwrap();
    let address = remote.path().display().to_string();
    dir.git(&["remote", "add", "origin", &address]).unwrap();
    // `develop` is ahead and exists only on the remote; the work goes on another branch.
    dir.git(&["checkout", "--quiet", "-b", "develop"]).unwrap();
    fs::write(dir.path().join("newer.txt"), "").unwrap();
    dir.commit_all().unwrap();
    let develop = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.git(&["push", "--quiet", "origin", "develop"]).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/x", "main"])
        .unwrap();
    dir.git(&["branch", "--quiet", "-D", "develop"]).unwrap();
    let main = dir.git_answer(&["rev-parse", "main"]).unwrap();
    let pushed = remote.git_answer(&["for-each-ref"]).unwrap();

    let (output, text) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    for (name, commit) in [
        ("main", &main),
        ("feature/x", &main),
        ("develop", &develop),
        ("kit/devflow-install^", &develop),
    ] {
        assert_eq!(
            &dir.git_answer(&["rev-parse", name]).unwrap(),
            commit,
            "{name}"
        );
    }
    assert_empty_branch(&dir, "gh-pages").unwrap();
    assert_eq!(remote.git_answer(&["for-each-ref"]).unwrap(), pushed);
    for step in [
        "git push --set-upstream origin gh-pages\n",
        "git push --set-upstream origin kit/devflow-install\n",
        "pull request from kit/devflow-install into develop",
    ] {
        assert!(text.contains(step), "{text}");
    }
}

#[test]
fn e02_t05_c2_shared_files_keep_every_line() {
    let own = [
        (".gitignore", "*.log\n!.vscode/\n"),
        ("AGENTS.md", "# Our guide\n\nUse tabs."),
        ("CLAUDE.md", "Be brief.\n"),
        ("docs/plan/ideas.md", "idea\n"),
    ];
    let dir = project("existing-files", "main", &own).unwrap();
    let agents = dir.path().join("AGENTS.md");
    fs::set_permissions(&agents, fs::Permissions::from_mode(0o600)).unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    let read = |file: &str| fs::read_to_string(dir.path().join(file)).unwrap();
    let ignore = read(".gitignore");
    assert!(ignore.starts_with("# devflow:start"), "{ignore}");
    assert!(
        ignore.ends_with("# devflow:end\n\n*.log\n!.vscode/\n"),
        "{ignore}"
    );
    let guide = read("AGENTS.md");
    let start = "# Our guide\n\nUse tabs.\n\n<!-- devflow:start";
    assert!(guide.starts_with(start), "{guide}");
    assert!(guide.ends_with("<!-- devflow:end -->\n"), "{guide}");
    assert_eq!(read("CLAUDE.md"), "Be brief.\n@AGENTS.md\n");
    assert_eq!(read("docs/plan/ideas.md"), "idea\n");
    assert!(!dir.path().join("docs/plan/.gitkeep").exists());
    let mode = fs::metadata(&agents).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    // Only the check commands are left to fill in.
    let output = dir.devflow(dir.path(), &["setup", "check"]).unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(text.matches("passed\n").count(), 3, "{text}");
}

#[test]
fn e02_t05_c2_a_link_to_the_guide_stays_a_link() {
    let dir = project("existing-link", "main", &[("AGENTS.md", "ours\n")]).unwrap();
    symlink("AGENTS.md", dir.path().join("CLAUDE.md")).unwrap();
    dir.commit_all().unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(dir.path().join("CLAUDE.md").is_symlink());
    let guide = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
    assert!(guide.starts_with("ours\n") && !guide.contains("@AGENTS.md"));
}

#[test]
fn e02_t05_c3_changes_that_are_not_committed_are_refused() {
    let dir = project("existing-changed", "main", &[]).unwrap();
    fs::write(dir.path().join("code.txt"), "changed\n").unwrap();
    assert_refused(&dir, "not committed").unwrap();
    dir.git(&["add", "code.txt"]).unwrap();
    assert_refused(&dir, "not committed").unwrap();
    dir.commit_all().unwrap();
    fs::write(dir.path().join("new.txt"), "").unwrap();
    assert_refused(&dir, "not committed").unwrap();
}

#[test]
fn e02_t05_c3_a_project_with_devflow_or_with_a_plan_is_refused() {
    for (name, file, expected) in [
        ("devflow", ".devflow/config.yml", "has devflow already"),
        ("plan", "docs/plan/plan.md", "`devflow migrate all`"),
    ] {
        let dir = project(&format!("existing-{name}"), "develop", &[(file, "")]).unwrap();
        assert_refused(&dir, expected).unwrap();
        // Also when only `develop` has it and another branch is checked out.
        dir.git(&["checkout", "--quiet", "-b", "other"]).unwrap();
        fs::remove_file(dir.path().join(file)).unwrap();
        dir.commit_all().unwrap();
        assert_refused(&dir, expected).unwrap();
    }
}

#[test]
fn e02_t05_c3_a_plan_in_a_folder_without_commits_is_refused() {
    let dir = TempDir::new("existing-plan-only").unwrap();
    fs::create_dir_all(dir.path().join("docs/plan")).unwrap();
    fs::write(dir.path().join("docs/plan/plan.md"), "").unwrap();
    let (output, _) = init(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("`devflow migrate all`"), "{message}");
    assert!(!dir.path().join(".git").exists());
}

#[test]
fn an_ignored_file_or_a_link_in_the_way_is_refused() {
    let dir = project("existing-private", "main", &[(".gitignore", "CLAUDE.md\n")]).unwrap();
    fs::write(dir.path().join("CLAUDE.md"), "private\n").unwrap();
    assert_refused(&dir, "writes there: CLAUDE.md.").unwrap();
    fs::remove_file(dir.path().join("CLAUDE.md")).unwrap();
    symlink("code.txt", dir.path().join("AGENTS.md")).unwrap();
    dir.commit_all().unwrap();
    assert_refused(&dir, "writes there: AGENTS.md.").unwrap();
}

#[test]
fn an_install_that_is_not_merged_yet_is_refused() {
    let dir = project("existing-twice", "main", &[]).unwrap();
    init(&dir).unwrap();
    assert_refused(&dir, "has devflow already").unwrap();
    dir.git(&["checkout", "--quiet", "main"]).unwrap();
    assert_refused(&dir, "the branch kit/devflow-install exists").unwrap();
}

#[test]
fn an_install_that_cannot_finish_is_taken_back() {
    let own = [
        ("AGENTS.md", "ours\n"),
        (".gitignore", "a\n# devflow:start\n"),
    ];
    let dir = project("existing-marker", "work", &own).unwrap();
    assert_refused(&dir, ".gitignore:2: ").unwrap();

    fs::write(dir.path().join(".gitignore"), "a\n").unwrap();
    dir.commit_all().unwrap();
    let hook = dir.path().join(".git/hooks/pre-commit");
    fs::create_dir_all(dir.path().join(".git/hooks")).unwrap();
    fs::write(&hook, "#!/bin/sh\necho no commits today >&2\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    assert_refused(&dir, "no commits today").unwrap();
    dir.git(&["checkout", "--quiet", "--detach"]).unwrap();
    assert_refused(&dir, "no commits today").unwrap();
}
