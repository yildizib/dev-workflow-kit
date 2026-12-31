use std::fs;
use std::io;
use std::process::Output;

use crate::hook_branches::{assert_stopped, git, project_with};
use crate::repository::TempDir;

/// Passes when no file of the project says `bad`, and writes down what it was called with.
const CHECK: &str = r#"#!/bin/sh
name=$1; shift
for file in "$@"; do echo "$name $file" >> "$LOG"; done
[ $# -gt 0 ] || echo "$name" >> "$LOG"
if grep -rl bad code 2>/dev/null; then echo "$name found it"; exit 3; fi
"#;

/// A project on a task branch. Its checks run a script that is committed.
fn project(name: &str) -> io::Result<TempDir> {
    let commands = ["format", "lint", "unused", "compile"];
    let commands = commands.map(|name| format!("sh check.sh {name} \"$@\""));
    let dir = project_with(name, commands.each_ref().map(String::as_str))?;
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])?;
    dir.script("check.sh", CHECK)?;
    fs::create_dir(dir.path().join("code"))?;
    dir.write_code("code/a.txt", "good")?;
    dir.git(&["add", "check.sh"])?;
    assert_passed(&dir.commit(&[])?);
    fs::remove_file(dir.log())?;
    Ok(dir)
}

fn assert_passed(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

pub trait Code {
    fn log(&self) -> std::path::PathBuf;
    fn logged(&self) -> io::Result<String>;
    fn write_code(&self, file: &str, text: &str) -> io::Result<()>;
    fn commit(&self, args: &[&str]) -> io::Result<Output>;
}

impl Code for TempDir {
    fn log(&self) -> std::path::PathBuf {
        self.path().join(".git/checks.log")
    }

    /// What the checks were called with since the last time.
    fn logged(&self) -> io::Result<String> {
        let text = match fs::read_to_string(self.log()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
            text => text?,
        };
        fs::remove_file(self.log())?;
        Ok(text)
    }

    /// Writes the file and stages it.
    fn write_code(&self, file: &str, text: &str) -> io::Result<()> {
        fs::write(self.path().join(file), text)?;
        self.git(&["add", "--", file])
    }

    fn commit(&self, args: &[&str]) -> io::Result<Output> {
        let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
        let mut command = self.command("git", self.path());
        command.env("LOG", self.log()).args(name).args([
            "commit",
            "--quiet",
            "--message=E01-T01: Change",
        ]);
        command.args(args).output()
    }
}

#[test]
fn e03_t03_c1_a_failed_quick_check_stops_the_commit_and_no_test_runs() {
    let dir = project("checks-failed").unwrap();
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config).unwrap();
    let text = text.replace("  tests:\n", "  tests: sh check.sh tests\n");
    fs::write(&config, text).unwrap();
    dir.git(&["add", ".devflow/config.yml"]).unwrap();
    dir.write_code("code/a.txt", "bad").unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(&dir, &output, "failed: format. ", &head).unwrap();
    let shown = String::from_utf8_lossy(&output.stderr);
    assert!(shown.contains("format found it"), "{shown}");
    assert!(!dir.logged().unwrap().contains("tests"));

    dir.write_code("code/a.txt", "better").unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
    assert!(!dir.logged().unwrap().contains("tests"));
}

#[test]
fn e03_t03_c1_a_check_without_a_command_stops_the_commit() {
    let dir = project_with("checks-empty", ["test -d .", "", "test -d .", ""]).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.write_code("code.txt", "good").unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(&dir, &output, "no command for: lint, compile", &head).unwrap();
    // Without any configuration nobody knows how to check.
    dir.git(&["rm", "--quiet", ".devflow/config.yml"]).unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(&dir, &output, ".devflow/config.yml is not", &head).unwrap();
}

#[test]
fn e03_t03_c2_the_checks_see_what_is_staged_and_not_the_working_copy() {
    let dir = project("checks-staged").unwrap();
    let file = dir.path().join("code/a.txt");
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.write_code("code/a.txt", "bad").unwrap();
    fs::write(&file, "good again").unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(&dir, &output, "failed: format", &head).unwrap();

    dir.write_code("code/a.txt", "better").unwrap();
    fs::write(&file, "bad").unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
    // Nothing of the developer was touched.
    assert_eq!(fs::read_to_string(&file).unwrap(), "bad");
    let status = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert_eq!(status.trim(), "M code/a.txt");

    // The other ways to say what a commit holds.
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = dir.commit(&["--all"]).unwrap();
    assert_stopped(&dir, &output, "failed: format", &head).unwrap();
    fs::write(dir.path().join("code/b.txt"), "good").unwrap();
    dir.git(&["add", "code"]).unwrap();
    assert_passed(&dir.commit(&["code/b.txt"]).unwrap());
    let changed = dir
        .git_answer(&["show", "--name-only", "--format="])
        .unwrap();
    assert_eq!(changed, "code/b.txt");
}

#[test]
fn e03_t03_c2_a_new_file_that_was_forgotten_is_not_seen() {
    let dir = project("checks-forgotten").unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.script(
        "check.sh",
        "#!/bin/sh\n[ ! -f code/a.txt ] || [ -f needed.txt ]\n",
    )
    .unwrap();
    dir.git(&["add", "check.sh"]).unwrap();
    fs::write(dir.path().join("needed.txt"), "").unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(&dir, &output, "failed: format", &head).unwrap();
    dir.git(&["add", "needed.txt"]).unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
}

#[test]
fn e03_t03_c2_the_copy_is_prepared_when_it_is_new_and_when_it_is_too_old() {
    let dir = project("checks-setup").unwrap();
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config).unwrap();
    // What has to be installed changes with a file of the project.
    let setup = "setup: cp wanted.txt installed.txt\n";
    fs::write(&config, text.replace("setup:\n", setup)).unwrap();
    let check = "#!/bin/sh\ncmp wanted.txt installed.txt\n";
    dir.script("check.sh", check).unwrap();
    fs::write(dir.path().join(".git/info/exclude"), "installed.txt\n").unwrap();
    fs::write(dir.path().join("installed.txt"), "other").unwrap();
    for wanted in ["one", "two"] {
        fs::write(dir.path().join("wanted.txt"), wanted).unwrap();
        dir.git(&["add", "--all"]).unwrap();
        fs::write(dir.path().join("note.txt"), "not staged").unwrap();
        assert_passed(&dir.commit(&[]).unwrap());
        fs::remove_file(dir.path().join("note.txt")).unwrap();
    }
}

#[test]
fn e03_t03_c2_a_worktree_checks_its_own_staged_files() {
    let dir = project("checks-worktree").unwrap();
    let other = TempDir::new("checks-worktree-other").unwrap();
    let tree = other.path().join("tree");
    let path = tree.display().to_string();
    dir.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        "feature/E01-T02-b",
        &path,
    ])
    .unwrap();
    let commit = || {
        dir.command("git", &tree)
            .env("LOG", dir.log())
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["commit", "--quiet", "--message=E01-T02: Change"])
            .output()
    };
    let add = || {
        let status = dir.command("git", &tree).args(["add", "code"]).status();
        assert!(status.unwrap().success());
    };
    for (staged, not_staged, expected) in [("bad", "good", 1), ("better", "bad", 0)] {
        fs::write(tree.join("code/a.txt"), staged).unwrap();
        add();
        fs::write(tree.join("code/a.txt"), not_staged).unwrap();
        let output = commit().unwrap();
        assert_eq!(output.status.code(), Some(expected), "{output:?}");
    }
}

#[test]
fn e25_t04_c1_a_project_and_its_worktree_do_not_share_a_copy() -> std::io::Result<()> {
    let dir = project("checks-two-copies")?;
    let other = TempDir::new("checks-two-copies-other")?;
    let tree = other.path().join("tree");
    let path = tree.display().to_string();
    let branch = "feature/E01-T02-b";
    dir.git(&["worktree", "add", "--quiet", "-b", branch, &path])?;
    for (folder, id) in [(dir.path(), "E01-T01"), (&*tree, "E01-T02")] {
        fs::write(folder.join("code/a.txt"), "better")?;
        let status = dir.command("git", folder).args(["add", "code"]).status()?;
        assert!(status.success());
        // What is not staged makes the checks run in a copy.
        fs::write(folder.join("code/a.txt"), "bad")?;
        let output = dir
            .command("git", folder)
            .env("LOG", dir.log())
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["commit", "--quiet", &format!("--message={id}: Change")])
            .output()?;
        assert!(output.status.success(), "{output:?}");
    }
    let places = fs::read_dir(dir.copies())?.collect::<std::io::Result<Vec<_>>>()?;
    assert_eq!(places.len(), 2, "{places:?}");
    for place in places {
        assert!(place.path().join("staged/.git").is_file(), "{place:?}");
    }
    Ok(())
}

#[test]
fn e03_t03_c3_the_commands_get_the_staged_files_and_documents_run_none() {
    let dir = project("checks-files").unwrap();
    dir.write_code("code/a b\u{11f}.txt", "good").unwrap();
    dir.write_code("-dash.txt", "good").unwrap();
    dir.git(&["rm", "--quiet", "code/a.txt"]).unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
    let logged = dir.logged().unwrap();
    let mut lint: Vec<_> = logged
        .lines()
        .filter_map(|line| line.strip_prefix("lint "))
        .collect();
    lint.sort_unstable();
    assert_eq!(lint, ["./-dash.txt", "code/a b\u{11f}.txt"], "{logged}");

    dir.write_code("docs/idea.md", "bad").unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
    assert_eq!(dir.logged().unwrap(), "");
    // Published pages are no code either.
    dir.git(&["checkout", "--quiet", "-b", "pages/news", "gh-pages"])
        .unwrap();
    dir.write_code("index.html", "bad").unwrap();
    let output = git(&dir, &["commit", "--quiet", "--message=News"]).unwrap();
    assert_passed(&output);
}

#[test]
fn e27_t02_c1_a_commit_runs_the_checks_that_when_moved_to_it_and_not_the_ones_moved_away() {
    let dir = project("checks-when").unwrap();
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config).unwrap();
    let text = text.replace("  tests:\n", "  tests: sh check.sh tests\n");
    fs::write(
        &config,
        format!("{text}when:\n  lint: epic\n  tests: commit\n"),
    )
    .unwrap();
    dir.git(&["add", ".devflow/config.yml"]).unwrap();
    dir.write_code("code/a.txt", "changed").unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
    let logged = dir.logged().unwrap();
    for name in ["format", "unused", "compile", "tests"] {
        assert!(logged.contains(name), "{name}: {logged}");
    }
    assert!(!logged.contains("lint"), "{logged}");
}

#[test]
fn e28_t08_c1_a_check_that_does_nothing_stops_the_commit_and_names_not_applicable() {
    let dir = project_with(
        "checks-nothing",
        ["true", "test -d .", "echo ok", "test -d ."],
    )
    .unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    dir.write_code("code.txt", "good").unwrap();
    let output = dir.commit(&[]).unwrap();
    assert_stopped(
        &dir,
        &output,
        "no command for: format (`true` does nothing), unused_imports (`echo ok` does nothing)",
        &head,
    )
    .unwrap();
    assert!(String::from_utf8_lossy(&output.stderr).contains("not_applicable"));
}

#[test]
fn e28_t08_c2_a_real_command_that_starts_with_these_words_lets_the_commit_through() {
    let dir = project_with(
        "checks-real",
        [
            "true && test -d .",
            "echo x | cat",
            "test -d .",
            "echo x && test -d .",
        ],
    )
    .unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    dir.write_code("code.txt", "good").unwrap();
    assert_passed(&dir.commit(&[]).unwrap());
}
