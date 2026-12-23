use std::fs;
use std::io;
use std::process::Command;

use crate::hook_branches::project;
use crate::repository::TempDir;

/// A `gh` that knows one open pull request, and answers for no other branch.
const GH: &str = "#!/bin/sh
case \"$1 $2\" in
  \"pr list\") [ \"$4\" = feature/12/migrate-plan ] && echo \"7 OPEN \"; exit 0 ;;
esac
";

/// A project under way: a plan of an older layout, parts of an earlier kit, no `develop`, and
/// two branches with names that devflow does not use.
fn under_way(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=main"])?;
    for (path, text) in [
        ("src/main.rs", "fn main() {}\n"),
        ("PLAN.md", "# Plan\n- the card\n"),
        ("plan/epics/E01-card/epic.md", "# E01\n"),
        ("logs/qa/run.md", "run\n"),
        (".devflow/qa.conf", "test=make test\n"),
        ("scripts/tool.sh", "echo tool\n"),
    ] {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap_or(dir.path()))?;
        fs::write(file, text)?;
    }
    dir.commit_all()?;
    dir.git(&["branch", "feature/12/migrate-plan"])?;
    dir.git(&["branch", "fix-login"])?;
    Ok(dir)
}

struct Run {
    code: Option<i32>,
    said: String,
}

/// Runs `migrate all`, with the stand-in `gh` on the path when `with_gh` is set.
fn preview(dir: &TempDir, with_gh: bool) -> io::Result<Run> {
    let bin = dir.path().join(".git/fake-gh");
    if with_gh {
        dir.script(".git/fake-gh/gh", GH)?;
    }
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    let path = match with_gh {
        true => format!("{}:/usr/bin:/bin", bin.display()),
        false => "/usr/bin:/bin".to_owned(),
    };
    let output = command
        .args(["migrate", "all"])
        .env("PATH", path)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok(Run {
        code: output.status.code(),
        said: String::from_utf8_lossy(&text).into_owned(),
    })
}

fn state(dir: &TempDir) -> io::Result<String> {
    let status = dir.git_answer(&["status", "--porcelain"])?;
    let branches = dir.git_answer(&["branch", "--format=%(refname:short) %(objectname)"])?;
    Ok(format!(
        "{status}|{branches}|{}",
        dir.git_answer(&["rev-parse", "HEAD"])?
    ))
}

#[test]
fn e10_t03_c1_the_preview_lists_obstacles_old_plans_and_what_would_move_and_changes_nothing()
-> io::Result<()> {
    let dir = under_way("migrate-all-preview")?;
    let before = state(&dir)?;
    let run = preview(&dir, true)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    let said = &run.said;
    assert!(said.contains("there is no branch develop"), "{said}");
    assert!(said.contains("feature/12/migrate-plan has a name that devflow does not use; it has the open pull request #7"), "{said}");
    assert!(
        said.contains(
            "fix-login has a name that devflow does not use; it has no open pull request"
        ),
        "{said}"
    );
    assert!(
        said.contains("  PLAN.md\n") && said.contains("  plan/epics/E01-card/epic.md\n"),
        "{said}"
    );
    assert!(
        said.contains("Parts of an earlier kit") && said.contains("  .devflow/qa.conf"),
        "{said}"
    );
    assert!(
        said.contains("plan/ -> docs/plan/ (1 files)")
            && said.contains("logs/ -> docs/logs/ (1 files)"),
        "{said}"
    );
    assert!(
        said.contains("AGENTS.md is written") && said.contains("CLAUDE.md is written"),
        "{said}"
    );
    assert!(
        said.contains("no plan file is deleted, overwritten or converted here"),
        "{said}"
    );
    // Nothing is written: no file, no branch, no commit.
    assert_eq!(state(&dir)?, before);
    assert!(!dir.path().join(".devflow/version").exists());
    assert!(!dir.path().join("AGENTS.md").exists());

    // Without `gh` the pull requests cannot be asked, and it says so.
    let run = preview(&dir, false)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said.contains("its pull request could not be asked"),
        "{}",
        run.said
    );
    Ok(())
}

#[test]
fn e10_t03_c1_changes_that_are_not_committed_are_an_obstacle() -> io::Result<()> {
    let dir = under_way("migrate-all-changes")?;
    fs::write(dir.path().join("notes.txt"), "not committed\n")?;
    let run = preview(&dir, false)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said
            .contains("there are changes that are not committed"),
        "{}",
        run.said
    );
    Ok(())
}

#[test]
fn e10_t03_c2_a_project_with_devflow_no_repository_and_nothing_to_bring_are_refused()
-> io::Result<()> {
    let dir = project("migrate-all-has")?;
    let run = preview(&dir, false)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said.contains("has devflow already") && run.said.contains("migrate kit"),
        "{}",
        run.said
    );

    let dir = TempDir::new("migrate-all-nogit")?;
    let run = preview(&dir, false)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(run.said.contains("not in a git repository"), "{}", run.said);

    // A project with code only: no plan, no older layout, a `develop`, nothing else.
    let dir = TempDir::new("migrate-all-nothing")?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    fs::write(dir.path().join("code.txt"), "code\n")?;
    dir.commit_all()?;
    let run = preview(&dir, false)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said
            .contains("no plan, no older layout and no obstacle"),
        "{}",
        run.said
    );

    let dir = TempDir::new("migrate-all-empty")?;
    dir.git(&["init", "--quiet"])?;
    let run = Command::new(env!("CARGO_BIN_EXE_devflow"))
        .args(["migrate", "all"])
        .current_dir(dir.path())
        .output()?;
    assert_eq!(run.status.code(), Some(2), "{run:?}");
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("no commits"),
        "{run:?}"
    );
    Ok(())
}
