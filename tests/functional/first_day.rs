//! The first day of a project made with `devflow init --tracker github`: a release and a hotfix.

use std::fs;
use std::io;

use crate::fix::{CHECK, fill_in};
use crate::release::gh_env;
use crate::repository::TempDir;
use crate::task_pull_request::GH;
use crate::task_verify::{CONFIG, tests};

const PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 0.1.0: first

Must have:
- a card can be saved

### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest
";

const EPIC: &str = "# E01 skeleton\n\nStatus: accepted (2026-12-21)\n\n## Epic criteria\n\n- It starts.\n\n## Decisions\n";

/// A new project from `init --tracker github`: its hooks are on and the code is one version file.
fn first_day(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let output = dir.devflow_with_name(dir.path(), &["init", "--tracker", "github"])?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    dir.name_the_committer()?;
    Ok(dir)
}

/// Fills in what the developer fills in: the checks, the version and its raise, the plan and
/// the stand-in host. The fixture commit skips the hooks, as the other fixtures do.
fn fill_in_project(dir: &TempDir) -> io::Result<()> {
    let extra = "trackers: github\nversion: cat version.txt\n\
                 raise_version: echo {version} > version.txt\n";
    let write = |file: &str, text: &str| fs::write(dir.path().join(file), text);
    write(".devflow/config.yml", &format!("{CONFIG}{extra}"))?;
    write("version.txt", "0.0.0\n")?;
    write("check.sh", CHECK)?;
    write("tests.sh", "true\n")?;
    let ignore = fs::read_to_string(dir.path().join(".gitignore"))?;
    write(".gitignore", &format!("{ignore}/bin/\n/remote.git/\n"))?;
    write("docs/plan/plan.md", PLAN)?;
    fs::create_dir_all(dir.path().join("docs/plan/E01-skeleton"))?;
    write("docs/plan/E01-skeleton/epic.md", EPIC)?;
    dir.script("bin/gh", GH)?;
    // The host: a bare repository for the pushes.
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address])?;
    dir.git(&["remote", "add", "origin", &address])?;
    dir.commit_all()?;
    dir.git(&["push", "--quiet", "origin", "main", "develop"])
}

/// Runs devflow in the project with the stand-in `gh`, and gives how it ended and what it said.
fn devflow(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_command(args).envs(gh_env(dir)).output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

/// Runs a command that has to end well.
fn devflow_ok(dir: &TempDir, args: &[&str]) -> io::Result<String> {
    let (code, text) = devflow(dir, args)?;
    assert_eq!(code, Some(0), "devflow {args:?}: {text}");
    Ok(text)
}

/// What the ship of devflow leaves: the merge of the release on `main` and the tag. `develop`
/// does not get the merge. The fixture commands skip the hooks.
fn ship_as_devflow_does(dir: &TempDir) -> io::Result<()> {
    let off = ["-c", "core.hooksPath=/dev/null"];
    let on_main = [&off[..], &["checkout", "--quiet", "main"]].concat();
    dir.git(&on_main)?;
    let merge = [
        "merge",
        "--quiet",
        "--no-ff",
        "-m",
        "Release 0.1.0",
        "release/0.1.0",
    ];
    dir.git(&[&off[..], &merge].concat())?;
    dir.git(&["tag", "v0.1.0"])?;
    dir.git(&["checkout", "--quiet", "develop"])
}

/// The tests of the hotfix: one for the criterion of its task and one for that of the epic.
fn prove_the_hotfix(dir: &TempDir) -> io::Result<()> {
    let result = tests(&[
        ("fix::e02_t01_c1_the_crash_is_gone", "ok"),
        ("fix::e02_c1_a_card_is_paid_again", "ok"),
    ]);
    fs::write(dir.path().join("tests.sh"), result)?;
    dir.commit_all()
}

#[test]
fn e26_t05_c4_a_project_from_init_goes_to_a_verified_release_and_a_verified_hotfix()
-> io::Result<()> {
    let dir = first_day("first-day")?;
    fill_in_project(&dir)?;

    // The release: ready, cut with the version raised in a commit of its own, and verified.
    devflow_ok(&dir, &["release", "check"])?;
    let text = devflow_ok(&dir, &["release", "start", "0.1.0"])?;
    assert!(text.contains("raised to 0.1.0"), "{text}");
    let subjects = dir.git_answer(&["log", "--format=%s", "develop..release/0.1.0"])?;
    assert!(
        subjects.contains("Release 0.1.0: Raise the version"),
        "{subjects}"
    );
    assert_eq!(dir.git_answer(&["show", "HEAD:version.txt"])?, "0.1.0");
    let text = devflow_ok(&dir, &["release", "verify"])?;
    assert!(text.contains("Release 0.1.0 is verified"), "{text}");

    // The ship is not the matter here: its result is played with git.
    ship_as_devflow_does(&dir)?;

    // The hotfix: approved, the version raised by devflow in a commit of its own, and verified.
    devflow_ok(&dir, &["fix", "start", "card-crash"])?;
    fill_in(&dir, "docs/plan/E02-card-crash", "E02")?;
    devflow_ok(&dir, &["epic", "start", "--approved"])?;
    let raised = dir.git_answer(&["show", "HEAD:version.txt"])?;
    assert_eq!(raised, "0.1.1", "the version is raised by devflow");
    let files = dir.git_answer(&["show", "--name-only", "--format=", "HEAD"])?;
    assert_eq!(files, "version.txt");
    prove_the_hotfix(&dir)?;
    let text = devflow_ok(&dir, &["fix", "verify"])?;
    assert!(text.contains("verified"), "{text}");
    Ok(())
}
