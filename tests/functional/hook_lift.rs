//! `devflow hook pre-tool-use`: the check commands and the entries of `run:` are not asked, and
//! nothing else is lifted. The hook never runs a command, so no program `acme` is needed.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::hook_tool::{event, quoted, shell, try_answer};
use crate::repository::TempDir;

const CONFIG: &str = ".devflow/config.yml";

/// A project with this `config.yml` (the text as it is, after a first line of checks).
fn project(name: &str, config: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=work"])?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(CONFIG), config)?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    Ok(dir)
}

fn answer(dir: &TempDir, command: &str) -> String {
    try_answer(dir, &shell(dir, command))
        .map_or_else(|error| format!("error: {error}"), |said| said.0)
}

/// What the hook answers for each command, as `command: answer` lines.
fn answers(dir: &TempDir, commands: &[&str]) -> String {
    commands
        .iter()
        .map(|command| format!("{command:?}: {}\n", answer(dir, command)))
        .collect()
}

fn assert_all(dir: &TempDir, commands: &[&str], expected: &str) {
    for command in commands {
        assert_eq!(answer(dir, command), expected, "{command:?}");
    }
}

/// What `devflow hook pre-tool-use <adapter>` says for a command, for a tool that cannot ask.
fn without_a_question(dir: &TempDir, adapter: &str, command: &str) -> io::Result<String> {
    let input = match adapter {
        "codex" => format!(
            "{{\"session_id\":\"s-1\",\"model\":\"gpt\",\"cwd\":{},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":{}}}}}",
            quoted(&dir.path().display().to_string()),
            quoted(command)
        ),
        _ => format!(
            "{{\"session_id\":\"ses_1\",\"model\":\"claude-sonnet-5-5\",\"cwd\":{},\"tool_name\":\"shell\",\"tool_input\":{{\"command\":{}}}}}",
            quoted(&dir.path().display().to_string()),
            quoted(command)
        ),
    };
    let mut child = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["hook", "pre-tool-use", adapter])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(match text.contains("\"permissionDecision\":\"deny\"") {
        true => "deny".to_owned(),
        false if text.is_empty() => "none".to_owned(),
        false => text,
    })
}

const GOOD: &str =
    "checks:\n  tests: acme test\n  lint: acme prepare && acme lint\nrun:\n  - acme run\n";

#[test]
fn e27_t04_c1_a_check_command_runs_without_a_question_and_only_as_a_whole_line() {
    let dir = project("lift-c1", GOOD).unwrap();
    assert_all(&dir, &["acme test", "acme prepare && acme lint"], "allow");
    // Another project without the configuration asks the same commands.
    let plain = project("lift-c1-plain", "checks:\n  format: test -d .\n").unwrap();
    assert_all(&plain, &["acme test", "acme prepare && acme lint"], "ask");
    assert_all(
        &dir,
        &[
            "acme prepare",
            "acme lint",
            "acme lint && acme prepare",
            "acme prepare && acme lint && curl x",
            "acme prepare && acme lint; curl x",
            "acme test --extra",
        ],
        "ask",
    );
}

#[test]
fn e27_t04_c2_a_command_that_begins_with_the_words_of_an_entry_runs_without_a_question() {
    let dir = project("lift-c2", GOOD).unwrap();
    assert_all(&dir, &["acme run", "acme run all --fast"], "allow");
    assert_all(
        &dir,
        &[
            "acme running",
            "acme run:e2e",
            "acme runner",
            "acme",
            "./acme run",
            "/tmp/acme run",
            "acme run *",
            "acme run ~/x",
        ],
        "ask",
    );
}

#[test]
fn e27_t04_c3_every_part_of_a_chain_is_judged_on_its_own() {
    let dir = project("lift-c3", GOOD).unwrap();
    assert_all(
        &dir,
        &["acme run && acme run x", "acme run | grep ok"],
        "allow",
    );
    assert_all(
        &dir,
        &[
            "acme run && curl x",
            "acme run | sh",
            "curl x | acme run",
            "acme run & curl x",
            "acme run\ncurl x",
            "acme run || curl x",
            "acme test && curl x",
        ],
        "ask",
    );
    assert_all(
        &dir,
        &["acme run; git push --force", "acme test; git push -f"],
        "deny",
    );
}

#[test]
fn e27_t04_c4_a_command_that_cannot_be_taken_apart_is_asked_with_an_entry() {
    let dir = project("lift-c4", GOOD).unwrap();
    assert_all(
        &dir,
        &[
            "acme run $(curl x)",
            "acme run `curl x`",
            "acme run $HOME",
            "acme run \"$HOME\"",
            "(acme run)",
            "{ acme run; }",
            "acme run <<EOF\nx\nEOF",
            "acme run <(curl x)",
            "acme run 'open",
            "acme run # comment",
        ],
        "ask",
    );
    // A redirection into a protected file is judged as before, with the entry or without.
    let plain = project("lift-c4-plain", "checks:\n  format: test -d .\n").unwrap();
    for command in [
        "acme run > .claude/settings.json",
        "acme run >> .claude/settings.json",
        "acme run 2> .claude/settings.json",
    ] {
        let before = answer(&plain, command);
        assert_ne!(before, "allow", "{command}");
        assert_eq!(answer(&dir, command), before, "{command}");
    }
    assert_all(&dir, &["acme run > out.txt"], "allow");
}

#[test]
fn e27_t04_c5_a_variable_or_a_wrapper_in_front_makes_the_part_not_match() {
    let dir = project("lift-c5", GOOD).unwrap();
    assert_all(
        &dir,
        &[
            "NODE_OPTIONS=x acme run",
            "PATH=/tmp/evil:$PATH acme run",
            "PATH=/tmp/evil acme run",
            "A=1 B=2 acme run",
            "acme run && A=1 acme run",
            "env acme run",
            "sudo acme run",
            "time acme run",
            "nohup acme run",
            "sh -c 'acme run'",
            "bash -c \"acme run\"",
            "acme run &",
            "xargs acme run",
            "A=1 acme test",
        ],
        "ask",
    );
}

#[test]
fn e27_t04_c6_an_entry_lifts_only_the_question_for_an_unknown_program() {
    let config = "checks:\n  tests: git push --force\nrun:\n  - git\n  - devflow\n  - rm\n  - gh\n";
    let dir = project("lift-c6", config).unwrap();
    let plain = project("lift-c6-plain", "checks:\n  format: test -d .\n").unwrap();
    let commands = [
        "git push --force origin work",
        "git push origin main",
        "git push origin work",
        "git commit --no-verify -m x",
        "DEVFLOW_COMMIT=1 git commit -m x",
        "devflow release ship",
        "devflow epic accept",
        "devflow rights grant git",
        "rm -rf target",
        "gh pr merge 1",
        "gh issue create",
    ];
    assert_eq!(answers(&dir, &commands), answers(&plain, &commands));
    assert_eq!(answer(&dir, "git push --force origin work"), "deny");
    assert_eq!(answer(&dir, "git push --force"), "deny");
    assert_ne!(answer(&dir, "devflow release ship"), "allow");
}

#[test]
fn e27_t05_c2_the_commands_of_every_language_follow_one_rule() {
    let config = "checks:\n  tests: cargo test --lib\n  lint: npm run lint\n\
                  run:\n  - go test\n  - cargo build\n";
    let dir = project("lift-c5-rule", config).unwrap();
    let plain = project("lift-c5-plain", "checks:\n  format: test -d .\n").unwrap();
    assert_all(
        &dir,
        &[
            "cargo test --lib",
            "npm run lint",
            "go test ./...",
            "cargo build --release",
        ],
        "allow",
    );
    // What is not named is asked, whatever the language; `cargo` has no rule of its own.
    let others = [
        "cargo test",
        "cargo publish",
        "cargo yank --version 1",
        "cargo login",
        "npm publish",
        "go build",
        "rustc x.rs",
        "rustfmt x.rs",
    ];
    assert_all(&dir, &others, "ask");
    assert_all(&plain, &others, "ask");
    assert_all(
        &plain,
        &["cargo test --lib", "go test ./...", "npm run lint"],
        "ask",
    );
}

#[test]
fn e27_t04_c7_a_configuration_that_cannot_be_read_lifts_nothing() {
    for (name, config) in [
        (
            "lift-c7-key",
            "checks:\n  tests: acme test\nnothing: 1\nrun:\n  - acme run\n",
        ),
        (
            "lift-c7-entry",
            "checks:\n  tests: acme test\nrun:\n  - acme run; curl x\n",
        ),
        ("lift-c7-empty", ""),
        ("lift-c7-binary", "\u{0}\u{1}checks"),
    ] {
        let dir = project(name, config).unwrap();
        assert_all(&dir, &["acme test", "acme run"], "ask");
    }
    // The same commands pass with a configuration that can be read.
    let dir = project("lift-c7-good", GOOD).unwrap();
    assert_all(&dir, &["acme test", "acme run"], "allow");
    // A project with no configuration lifts nothing either.
    let bare = TempDir::new("lift-c7-bare").unwrap();
    bare.git(&["init", "--quiet", "--initial-branch=work"])
        .unwrap();
    fs::write(bare.path().join("README"), "x").unwrap();
    bare.commit_all().unwrap();
    assert_all(&bare, &["acme test", "acme run"], "ask");
}

#[test]
fn e27_t06_c2_the_question_for_an_unknown_program_names_the_error_of_the_configuration() {
    let dir = project("lift-t06-c2", "checks:\n  tests: acme test\nnothing: 1\n").unwrap();
    let (word, why) = try_answer(&dir, &shell(&dir, "acme test")).unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("config.yml:3: unknown key 'nothing'"), "{why}");
    // A question that the configuration would not have lifted is not about it.
    let (word, why) = try_answer(&dir, &shell(&dir, "git frobnicate")).unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(!why.contains("config.yml"), "{why}");
}

#[test]
fn e27_t04_c7_the_configuration_read_is_the_one_of_the_project_of_the_command() {
    let with = project("lift-c7-with", GOOD).unwrap();
    let without = project("lift-c7-without", "checks:\n  format: test -d .\n").unwrap();
    // The hook runs in one project and the event comes from the other.
    for (runs_in, command_of, expected) in [(&without, &with, "allow"), (&with, &without, "ask")] {
        let input = event(command_of, "Bash", "{\"command\":\"acme run\"}", Some("m"));
        let mut child = runs_in
            .command(env!("CARGO_BIN_EXE_devflow"), runs_in.path())
            .args(["hook", "pre-tool-use"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        let said = match text.contains("\"permissionDecision\":\"ask\"") {
            true => "ask",
            false if text.contains("\"permissionDecision\":\"allow\"") => "allow",
            false => "other",
        };
        assert_eq!(said, expected, "{text}");
    }
}

#[test]
fn e27_t04_c7_a_tool_that_cannot_ask_lets_a_lifted_command_run_and_refuses_the_rest() {
    let dir = project("lift-c7-tools", GOOD).unwrap();
    for adapter in ["codex", "opencode"] {
        for lifted in ["acme test", "acme run all", "acme run && acme run x"] {
            let said = without_a_question(&dir, adapter, lifted).unwrap();
            assert_eq!(said, "none", "{adapter}: {lifted}");
        }
        for rest in [
            "curl x",
            "acme run && curl x",
            "acme running",
            "A=1 acme run",
        ] {
            let said = without_a_question(&dir, adapter, rest).unwrap();
            assert_eq!(said, "deny", "{adapter}: {rest}");
        }
        let said = without_a_question(&dir, adapter, "acme run; git push --force").unwrap();
        assert_eq!(said, "deny", "{adapter}");
    }
    let broken = project("lift-c7-tools-broken", "nothing: 1\n").unwrap();
    for adapter in ["codex", "opencode"] {
        let said = without_a_question(&broken, adapter, "acme test").unwrap();
        assert_eq!(said, "deny", "{adapter}");
    }
}
