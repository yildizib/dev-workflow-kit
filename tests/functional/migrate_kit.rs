use std::fs;
use std::io;

use crate::hook_branches::project;
use crate::repository::TempDir;

const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// A project of an older devflow: its kit has an older version and a changed part of devflow,
/// and the project has files of its own, all committed on `develop`.
fn older(name: &str) -> io::Result<TempDir> {
    let dir = project(name)?;
    dir.git(&["checkout", "--quiet", "develop"])?;
    fs::write(dir.path().join(".devflow/version"), "0.0.1\n")?;
    let guide = fs::read_to_string(dir.path().join("AGENTS.md"))?;
    let marker = guide.find("<!-- devflow:start").unwrap_or(0);
    let end = guide[marker..].find('\n').map_or(marker, |at| marker + at);
    let old = format!(
        "{}\n- An old rule of an old devflow.{}",
        &guide[..=end],
        &guide[end + 1..]
    );
    fs::write(
        dir.path().join("AGENTS.md"),
        format!("{old}\nOur own rule: ship on friday.\n"),
    )?;
    fs::create_dir_all(dir.path().join("docs/plan"))?;
    fs::write(
        dir.path().join("docs/plan/plan.md"),
        "# Plan\n\nOur own plan.\n",
    )?;
    fs::write(dir.path().join("docs/notes.md"), "our notes\n")?;
    dir.commit_all()?;
    Ok(dir)
}

struct Run {
    code: Option<i32>,
    said: String,
}

fn migrate(dir: &TempDir) -> io::Result<Run> {
    let output = dir.devflow_with_name(dir.path(), &["migrate", "kit"])?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok(Run {
        code: output.status.code(),
        said: String::from_utf8_lossy(&text).into_owned(),
    })
}

fn branch(dir: &TempDir) -> io::Result<String> {
    Ok(dir
        .git_answer(&["branch", "--show-current"])?
        .trim()
        .to_owned())
}

#[test]
fn e10_t02_c1_the_kit_is_renewed_in_one_commit_on_a_branch_of_its_own() -> io::Result<()> {
    let dir = older("migrate-kit")?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said
            .contains(&format!("from devflow 0.0.1 to {CURRENT}")),
        "{}",
        run.said
    );
    assert!(
        run.said
            .contains("pull request from kit/devflow-update into develop")
            || run.said.contains("no remote"),
        "{}",
        run.said
    );
    assert_eq!(branch(&dir)?, "kit/devflow-update");
    assert_eq!(
        dir.git_answer(&["rev-list", "--count", "develop..HEAD"])?
            .trim(),
        "1"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(".devflow/version"))?,
        format!("{CURRENT}\n")
    );
    let guide = fs::read_to_string(dir.path().join("AGENTS.md"))?;
    assert!(!guide.contains("An old rule of an old devflow"), "{guide}");
    // The copy of the program and the git hooks are the new ones.
    assert!(dir.path().join(".devflow/bin/devflow").is_file());
    assert!(
        dir.git_answer(&["status", "--porcelain"])?
            .trim()
            .is_empty()
    );
    Ok(())
}

#[test]
fn e10_t02_c2_what_belongs_to_the_project_is_kept_and_a_current_kit_makes_no_branch()
-> io::Result<()> {
    let dir = older("migrate-kit-own")?;
    dir.name_the_committer()?;
    let config = fs::read_to_string(dir.path().join(".devflow/config.yml"))?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    let changed = dir.git_answer(&["diff", "--name-only", "develop..HEAD"])?;
    let mut files: Vec<&str> = changed.lines().collect();
    files.sort_unstable();
    assert_eq!(files, [".devflow/version", "AGENTS.md"], "{changed}");
    assert_eq!(
        fs::read_to_string(dir.path().join(".devflow/config.yml"))?,
        config
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("docs/plan/plan.md"))?,
        "# Plan\n\nOur own plan.\n"
    );
    assert!(
        fs::read_to_string(dir.path().join("AGENTS.md"))?.contains("Our own rule: ship on friday.")
    );

    // After the merge the kit is current: nothing is made.
    dir.git(&["checkout", "--quiet", "develop"])?;
    dir.git(&[
        "-c",
        "core.hooksPath=/dev/null",
        "merge",
        "--quiet",
        "--no-ff",
        "--message=merge",
        "kit/devflow-update",
    ])?;
    dir.git(&["branch", "--quiet", "-d", "kit/devflow-update"])?;
    let again = migrate(&dir)?;
    assert_eq!(again.code, Some(0), "{}", again.said);
    assert!(
        again.said.contains("kit of this project is current"),
        "{}",
        again.said
    );
    assert_eq!(branch(&dir)?, "develop");
    assert!(
        dir.git_answer(&["branch", "--list", "kit/*"])?
            .trim()
            .is_empty()
    );
    Ok(())
}

#[test]
fn e10_t02_c3_a_project_without_devflow_a_newer_one_changes_and_an_old_branch_are_refused()
-> io::Result<()> {
    // No devflow: a repository with a commit and a develop.
    let dir = TempDir::new("migrate-kit-none")?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    fs::write(dir.path().join("code.txt"), "code\n")?;
    dir.commit_all()?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said.contains("has no devflow")
            && run.said.contains("devflow init")
            && run.said.contains("migrate all"),
        "{}",
        run.said
    );

    // A newer devflow wrote the project.
    let dir = older("migrate-kit-newer")?;
    fs::write(dir.path().join(".devflow/version"), "99.0.0\n")?;
    dir.commit_all()?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said.contains("newer than this devflow") && run.said.contains("devflow update"),
        "{}",
        run.said
    );
    assert_eq!(branch(&dir)?, "develop");

    // Changes that are not committed.
    let dir = older("migrate-kit-changes")?;
    fs::write(dir.path().join("notes.txt"), "not committed\n")?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(run.said.contains("not committed"), "{}", run.said);

    // A branch of an earlier migration.
    let dir = older("migrate-kit-branch")?;
    dir.git(&["branch", "kit/devflow-update"])?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said.contains("kit/devflow-update exists already"),
        "{}",
        run.said
    );
    assert_eq!(branch(&dir)?, "develop");
    assert_eq!(
        fs::read_to_string(dir.path().join(".devflow/version"))?,
        "0.0.1\n"
    );
    Ok(())
}

/// The old project of `older`, with `github` named as its tracker.
fn older_on_github(name: &str) -> io::Result<TempDir> {
    let dir = older(name)?;
    let path = dir.path().join(".devflow/config.yml");
    let config = fs::read_to_string(&path)?.replace("\ntrackers:\n", "\ntrackers: github\n");
    fs::write(&path, config)?;
    dir.commit_all()?;
    Ok(dir)
}

const WORKFLOW: &str = ".github/workflows/release.yml";

#[test]
fn e23_t03_c1_the_workflow_is_written_for_a_named_host_and_a_changed_one_is_left() -> io::Result<()>
{
    let dir = older_on_github("migrate-workflow")?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    let text = fs::read_to_string(dir.path().join(WORKFLOW))?;
    assert!(text.contains("workflow_dispatch:"), "{text}");

    // A project that changed the file keeps its own.
    let own = older_on_github("migrate-workflow-own")?;
    fs::create_dir_all(own.path().join(".github/workflows"))?;
    fs::write(own.path().join(WORKFLOW), "name: our own\n")?;
    own.commit_all()?;
    let run = migrate(&own)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert_eq!(
        fs::read_to_string(own.path().join(WORKFLOW))?,
        "name: our own\n"
    );

    // Without a tracker there is no host and no file.
    let local = older("migrate-workflow-local")?;
    migrate(&local)?;
    assert!(!local.path().join(WORKFLOW).exists());
    Ok(())
}

#[test]
fn e25_t05_c5_the_workflow_of_an_older_devflow_is_renewed_and_a_changed_one_is_named()
-> io::Result<()> {
    let old = include_str!("release-0.3.0.yml");
    let with = |name: &str, text: &str| -> io::Result<TempDir> {
        let dir = older_on_github(name)?;
        fs::create_dir_all(dir.path().join(".github/workflows"))?;
        fs::write(dir.path().join(WORKFLOW), text)?;
        dir.commit_all()?;
        Ok(dir)
    };
    let left = format!("Left as it is: {WORKFLOW}");

    let dir = with("migrate-workflow-older", old)?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said.contains(&format!("Renewed: {WORKFLOW}")),
        "{}",
        run.said
    );
    assert!(!run.said.contains(&left), "{}", run.said);
    assert_eq!(
        fs::read_to_string(dir.path().join(WORKFLOW))?,
        include_str!("../../src/adapters/github/release.yml")
    );

    let changed = old.replace("macos-14", "macos-15");
    let dir = with("migrate-workflow-changed", &changed)?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(run.said.contains(&left), "{}", run.said);
    assert_eq!(fs::read_to_string(dir.path().join(WORKFLOW))?, changed);
    Ok(())
}

#[test]
fn e26_t03_c2_the_workflow_is_written_also_when_the_kit_is_current() -> io::Result<()> {
    let dir = project("migrate-kit-only-host")?;
    dir.git(&["checkout", "--quiet", "develop"])?;
    // Nothing of the kit is older here.
    let run = migrate(&dir)?;
    assert!(
        run.said.contains("kit of this project is current"),
        "{}",
        run.said
    );
    let config = dir.path().join(".devflow/config.yml");
    let text = fs::read_to_string(&config)?;
    let text = text.replace("\ntrackers:\n", "\ntrackers: github\n");
    fs::write(&config, text)?;
    dir.commit_all()?;
    let run = migrate(&dir)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert_eq!(branch(&dir)?, "kit/devflow-update");
    let changed = dir.git_answer(&["diff", "--name-only", "develop", "HEAD"])?;
    assert_eq!(changed.trim(), ".github/workflows/release.yml");
    // What was missing is there now.
    let output = dir.devflow(dir.path(), &["setup", "check"])?;
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(said.contains("  host files       passed\n"), "{said}");
    Ok(())
}
