use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;

const CHECKS: [&str; 12] = [
    "format",
    "lint",
    "unused_imports",
    "compile",
    "build",
    "tests",
    "architecture",
    "functional",
    "screen",
    "end_to_end",
    "coverage",
    "dependency_scan",
];

const KIT: [&str; 4] = [".devflow/version", ".gitignore", "AGENTS.md", "CLAUDE.md"];

/// Only the version has to be a real one: it decides which program runs.
fn content_of(file: &str) -> &'static str {
    if file == ".devflow/version" {
        env!("CARGO_PKG_VERSION")
    } else {
        ""
    }
}

/// A repository with every file of the kit, in which every check passes, except for the lines given in `changed`:
/// the name of a check and its command, or `None` to leave the check out.
fn project(name: &str, changed: &[(&str, Option<&str>)], rest: &str) -> io::Result<TempDir> {
    let mut config = String::from("checks:\n");
    for check in CHECKS {
        let command = changed.iter().find(|(name, _)| *name == check);
        if let Some(command) = command.map_or(Some("test -d ."), |(_, command)| *command) {
            config += &format!("  {check}: {command}\n");
        }
    }
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    for file in KIT {
        fs::write(dir.path().join(file), content_of(file))?;
    }
    fs::write(dir.path().join(".devflow/config.yml"), config + rest)?;
    Ok(dir)
}

fn setup_check(dir: &TempDir) -> io::Result<(Output, String)> {
    let output = dir.devflow(dir.path(), &["setup", "check"])?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output, text))
}

/// The words behind the name of the check.
fn result<'a>(text: &'a str, check: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  "))
        .find_map(|line| line.strip_prefix(check)?.strip_prefix(' '))
        .map(str::trim)
}

#[test]
fn e02_t02_c1_every_command_runs_once_from_the_root_also_after_a_failed_one() {
    let changed = CHECKS.map(|check| (check, Some("sh note.sh")));
    let mut changed = changed.to_vec();
    changed[0].1 = Some("sh note.sh; echo to stdout; echo to stderr >&2; printf end; exit 3");
    let dir = project("setup-run", &changed, "setup: sh note.sh\n").unwrap();
    fs::write(dir.path().join("note.sh"), "pwd -P >> ran.txt\n").unwrap();
    let below = dir.path().join("a folder/ğ");
    fs::create_dir_all(&below).unwrap();

    let output = dir.devflow(&below, &["setup", "check"]).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let failed = "failed (exit status: 3): sh note.sh; echo to stdout; ";
    assert!(
        result(&text, "format").unwrap().starts_with(failed),
        "{text}"
    );
    assert!(
        text.contains("\n    to stdout\n    to stderr\n    end\n  lint "),
        "{text}"
    );
    for check in ["setup"].iter().chain(&CHECKS[1..]) {
        assert_eq!(result(&text, check), Some("passed"), "{text}");
    }
    let ran = fs::read_to_string(dir.path().join("ran.txt")).unwrap();
    let root = dir.path().display().to_string();
    assert_eq!(ran.lines().collect::<Vec<_>>(), vec![root; 13]);
}

#[test]
fn e02_t02_c2_a_failed_missing_or_empty_command_is_refused() {
    for (name, command, expected) in [
        ("failed", Some("false"), "failed (exit status: 1): false"),
        ("unknown", Some("no-such-tool"), "failed (exit status: 127)"),
        ("killed", Some("kill -9 $$"), "failed (signal: 9"),
        ("missing", None, "missing"),
        ("empty", Some(""), "empty"),
    ] {
        let name = format!("setup-{name}");
        let dir = project(&name, &[("lint", command)], "").unwrap();
        let (output, text) = setup_check(&dir).unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let found = result(&text, "lint").unwrap();
        assert!(found.starts_with(expected), "{text}");
        assert!(text.contains("Next step: "), "{text}");
    }
}

#[test]
fn e02_t02_c2_when_every_command_passes_the_check_passes() {
    let dir = project("setup-green", &[], "").unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(text.ends_with("Everything is in place.\n"), "{text}");
}

#[test]
fn e02_t02_c3_a_check_that_is_not_applicable_is_shown_with_its_reason() {
    let reason = "not_applicable:\n  screen: there are no screens\n";
    let dir = project("setup-not-applicable", &[("screen", None)], reason).unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        result(&text, "screen"),
        Some("not applicable: there are no screens")
    );
}

#[test]
fn e02_t02_c4_without_a_configuration_it_names_init() {
    let dir = TempDir::new("setup-no-config").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(text, "");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("`devflow init`"), "{message}");
}

#[test]
fn a_broken_configuration_runs_nothing() {
    let dir = project("setup-broken", &[("format", Some("touch ran"))], "x: y\n").unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(text, "");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(".devflow/config.yml:14: "), "{message}");
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn e02_t03_c1_a_tracked_file_that_an_ignore_rule_names_is_refused() {
    let dir = project("setup-ignored", &[], "").unwrap();
    fs::write(dir.path().join(".gitignore"), "*.log\n!kept.log\n").unwrap();
    for file in ["ğ a.log", "kept.log"] {
        fs::write(dir.path().join(file), "").unwrap();
    }
    dir.git(&["add", "--force", "ğ a.log"]).unwrap();
    // Ignored and not in git is what the rule is for.
    fs::write(dir.path().join("other.log"), "").unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(result(&text, "ignored files"), Some("failed"));
    assert!(text.contains("\n    \"ğ a.log\" is in git"), "{text}");
    assert!(
        !text.contains("kept.log") && !text.contains("other.log"),
        "{text}"
    );
}

#[test]
fn e02_t03_c2_a_reference_of_the_guide_that_leads_nowhere_is_refused() {
    let dir = project("setup-references", &[], "").unwrap();
    let guide = "Read `docs/plan.md`.\nThen `docs/session.md`, `.devflow/` and `main`.\n";
    fs::write(dir.path().join("AGENTS.md"), guide).unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let expected = "  references       failed\n    AGENTS.md:1: docs/plan.md does not exist\n  git";
    assert!(text.contains(expected), "{text}");

    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/plan.md"), "").unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(result(&text, "references"), Some("passed"));
}

#[test]
fn e02_t03_c3_a_missing_file_of_the_kit_is_named_with_the_command_that_restores_it() {
    let dir = project("setup-kit", &[], "").unwrap();
    for committed in [false, true] {
        if committed {
            dir.commit_all().unwrap();
        }
        for file in KIT {
            fs::remove_file(dir.path().join(file)).unwrap();
            let (output, text) = setup_check(&dir).unwrap();
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let command = if committed {
                format!("git checkout HEAD -- {file}")
            } else {
                "devflow migrate kit".to_owned()
            };
            let expected = format!(
                "  kit              failed\n    {file} is missing; `{command}` restores it\n  i"
            );
            assert!(text.contains(&expected), "{text}");
            fs::write(dir.path().join(file), content_of(file)).unwrap();
        }
    }
    // The command that is named really restores the file.
    fs::remove_file(dir.path().join("CLAUDE.md")).unwrap();
    dir.git(&["checkout", "--quiet", "HEAD", "--", "CLAUDE.md"])
        .unwrap();
    let (output, _) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e02_t03_c3_hooks_that_are_switched_off_are_named() {
    let dir = project("setup-hooks", &[], "").unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(result(&text, "git hooks"), Some("switched on"));

    dir.git(&["config", "core.hooksPath", "elsewhere"]).unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let found = result(&text, "git hooks").unwrap();
    let expected = "switched off for pre-commit, commit-msg, pre-push. The setting core.hooksPath sends git to elsewhere,";
    assert!(found.starts_with(expected), "{found}");
}

/// The words after `git hooks` in `devflow setup check`.
fn hooks_state(dir: &TempDir) -> io::Result<String> {
    let (output, text) = setup_check(dir)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let found = result(&text, "git hooks");
    Ok(found.map(str::to_owned).unwrap_or(text))
}

#[test]
fn e05_t12_c1_hooks_that_are_not_there_are_not_called_hooks_of_the_project() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project("setup-hooks-absent", &[], "").unwrap();
    let folder = dir.path().join(".git/hooks");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    // The owner of the folder can write to it whatever it says, as root does.
    let is_writable = fs::write(folder.join("probe"), "").is_ok();
    let found = hooks_state(&dir).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    if is_writable {
        return;
    }
    assert!(
        found.starts_with("switched off for pre-commit, commit-msg, pre-push."),
        "{found}"
    );
    assert!(
        found.contains("pre-commit, commit-msg, pre-push are not there yet. Run `devflow status`"),
        "{found}"
    );
    assert!(!found.contains("does not change"), "{found}");
    // The next step does what it says.
    assert_eq!(hooks_state(&dir).unwrap(), "switched on");
}

#[test]
fn e05_t12_c1_a_hook_of_the_project_is_told_apart_from_a_missing_one() {
    let dir = project("setup-hooks-own", &[], "").unwrap();
    dir.script(".git/hooks/pre-commit", "#!/bin/sh\nexit 0\n")
        .unwrap();
    let found = hooks_state(&dir).unwrap();
    assert!(found.starts_with("switched off for pre-commit. devflow does not change hooks in .git/hooks that it did not write (pre-commit)."), "{found}");
    assert!(
        found.contains("A shell script calls devflow with these lines at its top:"),
        "{found}"
    );
    assert!(!found.contains("not there yet"), "{found}");
    assert!(!found.contains("commit-msg"), "{found}");
}

#[test]
fn e05_t12_c1_a_hook_that_git_skips_names_the_command_to_run() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project("setup-hooks-loose", &[], "").unwrap();
    assert_eq!(hooks_state(&dir).unwrap(), "switched on");
    let hook = dir.path().join(".git/hooks/pre-push");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o644)).unwrap();
    let found = hooks_state(&dir).unwrap();
    let expected = "switched off for pre-push. pre-push is not executable, so git skips it. Run `chmod +x .git/hooks/pre-push`.";
    assert_eq!(found, expected);
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(hooks_state(&dir).unwrap(), "switched on");
}

#[test]
fn e05_t12_c1_a_folder_that_is_a_link_cannot_be_written() {
    let dir = project("setup-hooks-link", &[], "").unwrap();
    let hooks = dir.path().join(".git/hooks");
    let _ = fs::remove_dir_all(&hooks);
    let shared = TempDir::new("setup-hooks-link-shared").unwrap();
    std::os::unix::fs::symlink(shared.path(), &hooks).unwrap();
    let found = hooks_state(&dir).unwrap();
    assert!(
        found.contains("is a link, and devflow writes nothing through it"),
        "{found}"
    );
    assert!(
        found.contains("A shell script calls devflow with these lines at its top:"),
        "{found}"
    );
    assert!(!found.contains("does not change"), "{found}");
}

#[test]
fn e11_t06_c1_a_check_does_not_see_the_mark_of_a_background_run() {
    let command = r#"test -z "$DEVFLOW_EPIC_VERIFY_RUN""#;
    let dir = project("setup-marker", &[("lint", Some(command))], "").unwrap();
    // The program itself is started as the run, so it has the mark; what it starts has not.
    let output = dir
        .devflow_command(&["setup", "check"])
        .env("DEVFLOW_EPIC_VERIFY_RUN", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert_eq!(result(&text, "lint"), Some("passed"), "{text}");
}

const HOST: &str = "trackers: github\n";
const WORKFLOW: &str = ".github/workflows/release.yml";

#[test]
fn e26_t03_c1_a_missing_workflow_of_the_host_is_named_and_changes_no_exit() -> io::Result<()> {
    // Once everything else is in place, and once a check fails.
    for (name, lint, code) in [("green", "test -d .", 0), ("red", "false", 1)] {
        let changed = [("lint", Some(lint))];
        let dir = project(&format!("setup-host-{name}"), &changed, HOST)?;
        let (output, text) = setup_check(&dir)?;
        assert_eq!(output.status.code(), Some(code), "{text}");
        let said = result(&text, "host files").unwrap_or_default();
        for part in [WORKFLOW, "`devflow migrate kit`", "develop"] {
            assert!(said.contains(part), "{part}: {text}");
        }
        // Any text is a workflow of the project.
        fs::create_dir_all(dir.path().join(".github/workflows"))?;
        fs::write(dir.path().join(WORKFLOW), "name: mine\n")?;
        let (output, text) = setup_check(&dir)?;
        assert_eq!(output.status.code(), Some(code), "{text}");
        assert_eq!(result(&text, "host files"), Some("passed"), "{text}");
    }
    Ok(())
}

#[test]
fn e26_t03_c3_without_a_host_nothing_is_said_about_its_files() -> io::Result<()> {
    for (name, rest) in [("none", ""), ("empty", "trackers:\n")] {
        let dir = project(&format!("setup-no-host-{name}"), &[], rest)?;
        let (output, text) = setup_check(&dir)?;
        assert_eq!(output.status.code(), Some(0), "{text}");
        assert!(!text.contains("host files"), "{text}");
        assert!(!text.contains(WORKFLOW), "{text}");
    }
    Ok(())
}

#[test]
fn e27_t03_c4_an_entry_of_run_that_devflow_decides_itself_is_named_and_changes_no_exit() {
    let rest =
        "run:\n  - ls -l\n  - git status\n  - make test\n  - devflow status\n  - gh pr list\n";
    for (name, lint, code) in [("green", "test -d .", 0), ("red", "false", 1)] {
        let dir = project(&format!("setup-run-{name}"), &[("lint", Some(lint))], rest).unwrap();
        let (output, text) = setup_check(&dir).unwrap();
        assert_eq!(output.status.code(), Some(code), "{text}");
        let said = result(&text, "run list").unwrap_or_default();
        assert!(said.contains("no effect"), "{text}");
        for (entry, program) in [
            ("git status", "git"),
            ("devflow status", "devflow"),
            ("gh pr list", "gh"),
        ] {
            let line = text.lines().find(|line| line.contains(entry));
            let line = line.unwrap_or_default();
            assert!(line.contains(&format!("`{program}`")), "{entry}: {text}");
        }
        for entry in ["ls -l", "make test"] {
            assert!(!text.contains(entry), "{entry}: {text}");
        }
    }
}

#[test]
fn e27_t03_c4_a_list_without_such_an_entry_or_no_list_says_nothing() {
    for (name, rest) in [("plain", "run:\n  - ls -l\n  - make test\n"), ("none", "")] {
        let dir = project(&format!("setup-run-quiet-{name}"), &[], rest).unwrap();
        let (output, text) = setup_check(&dir).unwrap();
        assert_eq!(output.status.code(), Some(0), "{text}");
        assert!(!text.contains("run list"), "{text}");
    }
}

#[test]
fn e27_t05_c4_setup_check_gives_the_coverage_command_the_threshold_and_no_file() {
    let command = "sh cov.sh {threshold} {changed_files}";
    let dir = project("setup-coverage", &[("coverage", Some(command))], "").unwrap();
    fs::write(
        dir.path().join("cov.sh"),
        "echo \"$#\" > args.txt\nprintf '%s\\n' \"$@\" >> args.txt\n",
    )
    .unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(0), "{text}");
    let args = fs::read_to_string(dir.path().join("args.txt")).unwrap();
    assert_eq!(args, "1\n80\n");
    // The threshold of the configuration is the one that it gets.
    let config = fs::read_to_string(dir.path().join(".devflow/config.yml")).unwrap();
    let config = config + "values:\n  coverage_threshold: 93\n";
    fs::write(dir.path().join(".devflow/config.yml"), config).unwrap();
    setup_check(&dir).unwrap();
    let args = fs::read_to_string(dir.path().join("args.txt")).unwrap();
    assert_eq!(args, "1\n93\n");
}

#[test]
fn e27_t05_c4_the_exit_code_of_the_coverage_command_alone_decides() {
    let command = "sh cov.sh {threshold}";
    let dir = project("setup-coverage-exit", &[("coverage", Some(command))], "").unwrap();
    // Whatever it says about a number, a success passes and an error fails.
    for (script, code, said) in [
        ("echo 'coverage 3%'; exit 0", Some(0), "passed"),
        ("echo 'coverage 100%'; exit 1", Some(1), "failed"),
    ] {
        fs::write(dir.path().join("cov.sh"), script).unwrap();
        let (output, text) = setup_check(&dir).unwrap();
        assert_eq!(output.status.code(), code, "{text}");
        assert!(
            result(&text, "coverage").is_some_and(|r| r.starts_with(said)),
            "{text}"
        );
    }
}

#[test]
fn e27_t05_c3_a_configuration_with_results_is_refused_with_its_line() {
    let rest = "results:\n  coverage: lcov.info\n";
    let dir = project("setup-results", &[("format", Some("touch ran"))], rest).unwrap();
    let (output, text) = setup_check(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(text, "");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains(".devflow/config.yml:14: 'results' is not read any more"),
        "{message}"
    );
    for part in ["passed <test>", "{threshold}", "{changed_files}"] {
        assert!(message.contains(part), "{message}");
    }
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn e28_t08_c1_setup_check_says_a_command_that_does_nothing_is_no_command() -> io::Result<()> {
    let changed = [("lint", Some("true")), ("build", Some("echo ok"))];
    let dir = project("setup-nothing", &changed, "")?;
    let (output, text) = setup_check(&dir)?;
    assert_eq!(output.status.code(), Some(1), "{text}");
    for check in ["lint", "build"] {
        let said = result(&text, check).unwrap_or_default();
        assert!(said.contains("does nothing"), "{check}: {text}");
        assert!(said.contains("not_applicable"), "{check}: {text}");
    }
    assert_eq!(result(&text, "format"), Some("passed"), "{text}");
    Ok(())
}

#[test]
fn e28_t08_c2_setup_check_runs_a_real_command_that_starts_with_these_words() -> io::Result<()> {
    let changed = [
        ("lint", Some("true && test -d .")),
        ("build", Some("echo x | cat")),
    ];
    let dir = project("setup-real", &changed, "")?;
    let (output, text) = setup_check(&dir)?;
    assert_eq!(result(&text, "lint"), Some("passed"), "{text}");
    assert_eq!(result(&text, "build"), Some("passed"), "{text}");
    assert!(!text.contains("does nothing"), "{text}");
    let _ = output;
    Ok(())
}

#[test]
fn e28_t08_c4_setup_check_tells_an_empty_a_missing_and_a_not_applicable_check_as_before()
-> io::Result<()> {
    let changed = [("lint", Some("")), ("build", None), ("screen", None)];
    let dir = project(
        "setup-as-before",
        &changed,
        "not_applicable:\n  screen: none\n",
    )?;
    let (output, text) = setup_check(&dir)?;
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert_eq!(result(&text, "lint"), Some("empty"), "{text}");
    assert_eq!(result(&text, "build"), Some("missing"), "{text}");
    assert_eq!(
        result(&text, "screen"),
        Some("not applicable: none"),
        "{text}"
    );
    Ok(())
}
