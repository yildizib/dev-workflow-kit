//! `devflow init` with the host of the project, and its settings before it has code.

use std::fs;
use std::io;
use std::process::Output;

use crate::hook_branches::{assert_stopped, git};
use crate::init::{COMMITTED, files, init};
use crate::repository::TempDir;

const CONFIG: &str = ".devflow/config.yml";
const WORKFLOW: &str = ".github/workflows/release.yml";

fn committed(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["ls-tree", "-r", "--name-only", "HEAD"])
}

fn config(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["show", &format!("HEAD:{CONFIG}")])
}

fn code_of(output: &Output) -> Option<i32> {
    output.status.code()
}

#[test]
fn e26_t02_c1_the_named_tracker_is_in_the_first_commit() -> io::Result<()> {
    for (name, args) in [
        ("words", &["init", "--tracker", "github"][..]),
        ("sign", &["init", "--agent=codex", "--tracker=github"]),
    ] {
        let dir = TempDir::new(&format!("init-tracker-{name}"))?;
        let output = dir.devflow_with_name(dir.path(), args)?;
        assert_eq!(code_of(&output), Some(0), "{output:?}");
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(
            said.contains("\nHost: GitHub (`trackers: github`"),
            "{said}"
        );
        let paths = committed(&dir)?;
        assert!(paths.lines().any(|path| path == WORKFLOW), "{paths}");
        let text = config(&dir)?;
        assert!(text.contains("\ntrackers: github\n"), "{text}");
        let count = dir.git_answer(&["rev-list", "--count", "HEAD"])?;
        assert_eq!(count.trim(), "1");
        assert!(dir.git_answer(&["status", "--porcelain"])?.is_empty());
    }
    Ok(())
}

#[test]
fn e26_t02_c1_a_project_with_commits_gets_the_tracker_and_keeps_its_own_workflow() -> io::Result<()>
{
    for has_own in [false, true] {
        let dir = TempDir::new(&format!("init-tracker-commits-{has_own}"))?;
        dir.git(&["init", "--quiet", "--initial-branch=main"])?;
        fs::write(dir.path().join("code.txt"), "code\n")?;
        if has_own {
            fs::create_dir_all(dir.path().join(".github/workflows"))?;
            fs::write(dir.path().join(WORKFLOW), "name: mine\n")?;
        }
        dir.commit_all()?;
        let output = dir.devflow_with_name(dir.path(), &["init", "--tracker", "github"])?;
        assert_eq!(code_of(&output), Some(0), "{output:?}");
        assert!(config(&dir)?.contains("\ntrackers: github\n"));
        let said = String::from_utf8_lossy(&output.stdout);
        let workflow = dir.git_answer(&["show", &format!("HEAD:{WORKFLOW}")])?;
        assert_eq!(workflow.trim() == "name: mine", has_own, "{workflow}");
        let kept = format!("Left as it is: {WORKFLOW}");
        assert_eq!(said.contains(&kept), has_own, "{said}");
    }
    Ok(())
}

#[test]
fn e26_t02_c1_an_unknown_tracker_is_refused_and_nothing_is_written() -> io::Result<()> {
    let dir = TempDir::new("init-tracker-unknown")?;
    let before = files(dir.path())?;
    for (args, why) in [
        (
            &["init", "--tracker", "mystery"][..],
            "'mystery' is not a host that devflow knows; the hosts are: github",
        ),
        (&["init", "--tracker"], "needs the name of a tracker"),
        (
            &["init", "--tracker", "github", "--tracker", "github"],
            "takes one tracker",
        ),
    ] {
        let output = dir.devflow_with_name(dir.path(), args)?;
        assert_ne!(code_of(&output), Some(0), "{output:?}");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(said.contains(why), "{said}");
        assert!(!said.contains(".."), "{said}");
        assert_eq!(files(dir.path())?, before);
    }
    Ok(())
}

#[test]
fn e26_t02_c2_a_terminal_is_asked_for_the_tracker() -> io::Result<()> {
    // The first line answers the question about the agent tools.
    for (name, typed, is_github) in [("named", "\ngithub\n", true), ("empty", "\n\n", false)] {
        let dir = TempDir::new(&format!("init-asks-{name}"))?;
        let output = dir.devflow_in_terminal(&["init"], typed)?;
        assert_eq!(code_of(&output), Some(0), "{output:?}");
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(said.contains("issues and pull requests"), "{said}");
        assert_eq!(committed(&dir)?.contains(WORKFLOW), is_github);
        let line = if is_github {
            "\ntrackers: github\n"
        } else {
            "\ntrackers:\n"
        };
        assert!(config(&dir)?.contains(line));
        if !is_github {
            assert_eq!(committed(&dir)?.trim(), COMMITTED);
        }
    }
    // The option is the answer, so nothing is asked.
    let dir = TempDir::new("init-asks-option")?;
    let args = ["init", "--agent=claude", "--tracker=github"];
    let output = dir.devflow_in_terminal(&args, "")?;
    let said = String::from_utf8_lossy(&output.stdout);
    assert_eq!(code_of(&output), Some(0), "{said}");
    assert!(!said.contains("issues and pull requests"), "{said}");
    Ok(())
}

#[test]
fn e26_t02_c2_without_a_terminal_nothing_is_asked() -> io::Result<()> {
    let dir = TempDir::new("init-asks-nobody")?;
    let (output, said) = init(&dir)?;
    assert_eq!(code_of(&output), Some(0), "{output:?}");
    assert!(!said.contains("issues and pull requests"), "{said}");
    assert_eq!(committed(&dir)?.trim(), COMMITTED);
    Ok(())
}

/// A new project on a branch for documents, with `setting` in its staged configuration.
fn with_setting(name: &str, args: &[&str], from: &str, to: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let output = dir.devflow_with_name(dir.path(), args)?;
    assert_eq!(code_of(&output), Some(0), "{output:?}");
    dir.git(&["checkout", "--quiet", "-b", "docs/product"])?;
    let path = dir.path().join(CONFIG);
    let text = fs::read_to_string(&path)?;
    assert!(text.contains(from), "{text}");
    fs::write(path, text.replace(from, to))?;
    fs::write(dir.path().join("docs/product.md"), "# Shop\n")?;
    dir.git(&["add", CONFIG, "docs/product.md"])?;
    Ok(dir)
}

fn commit(dir: &TempDir) -> io::Result<Output> {
    git(dir, &["commit", "--quiet", "--message=Name the tracker"])
}

const OFF: &str = "\ntrackers:\n";
const ON: &str = "\ntrackers: github\n";

#[test]
fn e26_t02_c3_the_settings_of_a_project_without_code_need_no_check_command() -> io::Result<()> {
    let dir = with_setting("settings-first", &["init"], OFF, ON)?;
    let output = commit(&dir)?;
    assert_eq!(code_of(&output), Some(0), "{output:?}");

    // What devflow wrote itself, and a page about the project, are no code.
    let args = ["init", "--agent=claude,codex,opencode", "--tracker=github"];
    let limit = ("longest_epic_days: 14", "longest_epic_days: 7");
    let dir = with_setting("settings-kit", &args, limit.0, limit.1)?;
    let output = commit(&dir)?;
    assert_eq!(code_of(&output), Some(0), "{output:?}");
    Ok(())
}

#[test]
fn e26_t02_c3_the_secret_scanner_and_the_reader_still_see_the_settings() -> io::Result<()> {
    let key = ["AKIA", "Q7RZX2M4", "N8KPW3TD"].concat();
    let to = format!("{ON}# {key}\n");
    let dir = with_setting("settings-secret", &["init"], OFF, &to)?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    assert_stopped(&dir, &commit(&dir)?, CONFIG, &head)?;

    let dir = with_setting("settings-broken", &["init"], OFF, "\ntrackers: mystery\n")?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    assert_stopped(&dir, &commit(&dir)?, "unknown tracker 'mystery'", &head)
}

#[test]
fn e26_t02_c4_with_code_the_settings_need_the_check_commands() -> io::Result<()> {
    // The code is in the project already, and then only in the same commit.
    for is_there in [true, false] {
        let dir = with_setting(&format!("settings-code-{is_there}"), &["init"], OFF, ON)?;
        // Code does not belong on a documents branch.
        dir.git(&["branch", "--move", "feature/E26-T02-settings"])?;
        fs::write(dir.path().join("index.js"), "go()\n")?;
        dir.git(&["add", "index.js"])?;
        if is_there {
            let args = ["commit", "--quiet", "--no-verify", "--message=Code"];
            let output = git(&dir, &[&args[..], &["--", "index.js"]].concat())?;
            assert_eq!(code_of(&output), Some(0), "{output:?}");
        }
        let head = dir.git_answer(&["rev-parse", "HEAD"])?;
        let why = "no command for: format, lint, unused_imports, compile";
        assert_stopped(&dir, &commit(&dir)?, why, &head)?;
    }
    Ok(())
}
