use std::fs;
use std::io;
use std::process::Output;

use crate::init::init;
use crate::repository::TempDir;

/// A new project whose hooks git calls on every branch, also on the one without the kit.
pub fn project(name: &str) -> io::Result<TempDir> {
    project_with(name, ["true"; 4])
}

/// Its commands for the checks of a commit: format, lint, unused imports and compile.
pub fn project_with(name: &str, commands: [&str; 4]) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let (output, _) = init(&dir)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let config = dir.path().join(".devflow/config.yml");
    let mut text = fs::read_to_string(&config)?;
    let names = ["format", "lint", "unused_imports", "compile"];
    for (name, command) in names.iter().zip(commands) {
        text = text.replace(
            &format!("\n  {name}:\n"),
            &format!("\n  {name}: {command}\n"),
        );
    }
    fs::write(config, text)?;
    dir.commit_all()?;
    fs::create_dir_all(dir.path().join(".git/hooks"))?;
    for hook in ["pre-commit", "commit-msg", "pre-push"] {
        let kit = dir.path().join(".devflow/hooks").join(hook);
        fs::copy(kit, dir.path().join(".git/hooks").join(hook))?;
    }
    Ok(dir)
}

pub fn git(dir: &TempDir, args: &[&str]) -> io::Result<Output> {
    let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let mut command = dir.command("git", dir.path());
    command.args(name).args(args).output()
}

/// Stages `file` with new content and tries to commit it.
fn commit(dir: &TempDir, file: &str) -> io::Result<Output> {
    let path = dir.path().join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, file)?;
    dir.git(&["add", "--force", file])?;
    let branch = dir.git_answer(&["branch", "--show-current"])?;
    let id = match branch.split_once('/') {
        Some(("epic", _)) => "E01: ",
        Some(("feature", _)) => "E01-T01: ",
        _ => "",
    };
    let message = format!("--message={id}change");
    git(dir, &["commit", "--quiet", &message])
}

/// The hook stopped git, said `expected`, and there is no new commit.
pub fn assert_stopped(
    dir: &TempDir,
    output: &Output,
    expected: &str,
    head: &str,
) -> io::Result<()> {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(expected), "{message}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"])?, head);
    Ok(())
}

#[test]
fn e03_t01_c1_a_commit_on_a_permanent_branch_is_stopped() {
    let dir = project("branches-permanent").unwrap();
    for (branch, right) in [
        ("main", "hotfix/"),
        ("develop", "docs/<topic>"),
        ("gh-pages", "pages/<topic>"),
    ] {
        dir.git(&["checkout", "--quiet", branch]).unwrap();
        let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
        let output = commit(&dir, "page.html").unwrap();
        assert_stopped(&dir, &output, right, &head).unwrap();
        dir.git(&["rm", "--quiet", "--force", "page.html"]).unwrap();
    }
}

#[test]
fn e03_t01_c1_pages_are_committed_on_a_branch_that_starts_from_gh_pages() {
    let dir = project("branches-pages").unwrap();
    dir.git(&["checkout", "--quiet", "gh-pages"]).unwrap();
    // The way the message names: the staged file comes along.
    assert_eq!(commit(&dir, "page.html").unwrap().status.code(), Some(1));
    dir.git(&["switch", "--quiet", "--create", "pages/news"])
        .unwrap();
    let output = git(&dir, &["commit", "--quiet", "--message=news"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    // The merged pull request reaches this machine without a commit made here.
    dir.git(&["checkout", "--quiet", "gh-pages"]).unwrap();
    dir.git(&["merge", "--quiet", "--ff-only", "pages/news"])
        .unwrap();
}

#[test]
fn e03_t01_c1_a_merge_into_a_permanent_branch_is_stopped() {
    let dir = project("branches-merge").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    assert_eq!(commit(&dir, "idea.md").unwrap().status.code(), Some(0));
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = git(&dir, &["merge", "--no-ff", "--no-edit", "docs/idea"]).unwrap();
    assert_stopped(&dir, &output, "git merge --abort", &head).unwrap();
    dir.git(&["merge", "--abort"]).unwrap();
}

#[test]
fn e03_t01_c2_an_epic_branch_takes_only_the_plan_and_develop() {
    let dir = project("branches-epic").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "epic/E01-start"])
        .unwrap();
    let output = commit(&dir, "docs/plan/E01-start/tasks.md").unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = commit(&dir, "src/a b\u{11f}.txt").unwrap();
    assert_stopped(&dir, &output, "src/a b\u{11f}.txt", &head).unwrap();
    dir.git(&["reset", "--quiet", "--hard"]).unwrap();
    // Out of the plan folder is a change outside of it too.
    dir.git(&["mv", "docs/plan/E01-start/tasks.md", "tasks.md"])
        .unwrap();
    let output = git(&dir, &["commit", "--message=move"]).unwrap();
    assert_stopped(&dir, &output, "tasks.md", &head).unwrap();
    dir.git(&["reset", "--quiet", "--hard"]).unwrap();

    // A task that is not merged by a pull request.
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    let output = commit(&dir, "code.txt").unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    dir.git(&["checkout", "--quiet", "epic/E01-start"]).unwrap();
    let feature = ["merge", "--no-ff", "--no-edit", "feature/E01-T01-code"];
    let output = git(&dir, &feature).unwrap();
    assert_stopped(&dir, &output, "only develop is merged", &head).unwrap();
    dir.git(&["merge", "--abort"]).unwrap();

    // What a pull request brought to `develop`.
    dir.git(&["checkout", "--quiet", "-b", "docs/idea", "develop"])
        .unwrap();
    assert_eq!(commit(&dir, "idea.md").unwrap().status.code(), Some(0));
    dir.git(&["branch", "--force", "develop", "docs/idea"])
        .unwrap();
    dir.git(&["checkout", "--quiet", "epic/E01-start"]).unwrap();
    let output = git(&dir, &["merge", "--no-ff", "--no-edit", "develop"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e03_t01_c2_develop_is_also_merged_after_a_conflict_and_from_the_remote() {
    let dir = project("branches-conflict").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "epic/E01-start"])
        .unwrap();
    let plan = "docs/plan/plan.md";
    assert_eq!(commit(&dir, plan).unwrap().status.code(), Some(0));
    dir.git(&["checkout", "--quiet", "-b", "docs/idea", "develop"])
        .unwrap();
    fs::write(dir.path().join("code.txt"), "").unwrap();
    fs::write(dir.path().join(plan), "other").unwrap();
    dir.commit_all().unwrap();
    dir.git(&["update-ref", "refs/remotes/origin/develop", "HEAD"])
        .unwrap();
    dir.git(&["checkout", "--quiet", "epic/E01-start"]).unwrap();
    let output = git(&dir, &["merge", "--no-edit", "origin/develop"]).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    dir.git(&["add", plan]).unwrap();
    // `code.txt` lies outside of the plan, but it comes from `develop`.
    let output = git(&dir, &["commit", "--quiet", "--no-edit"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e03_t01_c3_a_staged_file_that_an_ignore_rule_names_is_stopped() {
    let dir = project("branches-ignored").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = commit(&dir, "node_modules/a.js").unwrap();
    assert_stopped(&dir, &output, "\n  node_modules/a.js", &head).unwrap();
    // The way the message names.
    dir.git(&["rm", "--quiet", "--cached", "node_modules/a.js"])
        .unwrap();
    assert!(dir.path().join("node_modules/a.js").exists());
    let output = commit(&dir, "code.txt").unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn a_hook_needs_a_name_it_knows() {
    let dir = TempDir::new("branches-name").unwrap();
    for (args, expected) in [
        (&["hook"][..], "'hook' needs a second word"),
        (&["hook", "post-merge"], "unknown command 'hook post-merge'"),
        (&["hook", "pre-commit"], "no usable git repository"),
        (&["hook", "commit-msg", "a", "b"], "no such argument: 'b'"),
        (&["hook", "commit-msg"], "needs the file with the message"),
    ] {
        let output = dir.devflow(dir.path(), args).unwrap();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(expected), "{message}");
    }
}
