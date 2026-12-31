//! A temporary folder with git, away from the git configuration of the user.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::hook_tool::{shell, try_answer};

pub struct TempDir {
    path: PathBuf,
    parent: PathBuf,
    /// The devflow home, beside the folder and not in it, as for a real project.
    home: PathBuf,
}

/// One step of the developer in a terminal: `on` is waited for in what came since the last step.
/// An empty `on` waits for any question of the developer.
pub struct Step<'a> {
    pub on: &'a str,
    pub then: Then<'a>,
}

pub enum Then<'a> {
    Type(&'a str),
    /// Makes an empty file, from the folder of the project.
    Touch(&'a str),
}

/// How the questions end that wait for an answer.
const QUESTIONS: [&str; 4] = [
    "Type yes or no: ",
    "(Enter is here): ",
    "Enter for none of them): ",
    "Enter for this machine only): ",
];

impl TempDir {
    /// `name` must be unique among the tests; they run side by side.
    pub fn new(name: &str) -> io::Result<Self> {
        // git answers with the real path; the temporary folder of macOS is a link.
        let parent = std::env::temp_dir().canonicalize()?;
        let path = parent.join(format!("devflow-{}-{name}", std::process::id()));
        let home = parent.join(format!("devflow-{}-{name}.home", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self { path, parent, home })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The place of the copies in which devflow checks and builds.
    pub fn copies(&self) -> PathBuf {
        self.home.join("copies")
    }

    pub fn git(&self, args: &[&str]) -> io::Result<()> {
        let output = self.command("git", &self.path).args(args).output()?;
        assert!(output.status.success(), "git {args:?}: {output:?}");
        Ok(())
    }

    /// Gives the project a name for commits, for a test that lets git or devflow commit.
    pub fn name_the_committer(&self) -> io::Result<()> {
        self.git(&["config", "user.name", "Test"])?;
        self.git(&["config", "user.email", "test@example.com"])
    }

    /// Commits everything that is not ignored, without the hooks.
    pub fn commit_all(&self) -> io::Result<()> {
        self.git(&["add", "--all"])?;
        let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
        self.git(
            &[
                &name[..],
                &["commit", "--quiet", "--no-verify", "--message=all"],
            ]
            .concat(),
        )
    }

    /// What `git` answers, without the line end.
    pub fn git_answer(&self, args: &[&str]) -> io::Result<String> {
        let output = self.command("git", &self.path).args(args).output()?;
        assert!(output.status.success(), "git {args:?}: {output:?}");
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned())
    }

    /// Like `devflow`, with a name for commits.
    pub fn devflow_with_name(&self, dir: &Path, args: &[&str]) -> io::Result<Output> {
        self.asked_when_approving(args)?;
        let mut command = self.command(env!("CARGO_BIN_EXE_devflow"), dir);
        for who in ["AUTHOR", "COMMITTER"] {
            command
                .env(format!("GIT_{who}_NAME"), "Test")
                .env(format!("GIT_{who}_EMAIL"), "test@example.com");
        }
        command.args(args).output()
    }

    /// The command `devflow` with these arguments, in the folder of the project, not started yet.
    pub fn devflow_command(&self, args: &[&str]) -> Command {
        // `ask_for` stops the test when the hook does not ask.
        let _ = self.asked_when_approving(args);
        let mut command = self.command(env!("CARGO_BIN_EXE_devflow"), &self.path);
        for who in ["AUTHOR", "COMMITTER"] {
            command
                .env(format!("GIT_{who}_NAME"), "Test")
                .env(format!("GIT_{who}_EMAIL"), "test@example.com");
        }
        command.args(args);
        command
    }

    pub fn devflow(&self, dir: &Path, args: &[&str]) -> io::Result<Output> {
        self.asked_when_approving(args)?;
        self.command(env!("CARGO_BIN_EXE_devflow"), dir)
            .args(args)
            .output()
    }

    /// Lets the real hook of Claude Code ask for the command `devflow <args>`, as it does before
    /// an agent runs a command that records an approval: the hook leaves its mark, and the command
    /// that follows (with no terminal, as an agent has it) is let in. The hook answers `ask`.
    pub fn ask_for(&self, args: &[&str]) -> io::Result<()> {
        self.ask_for_or_let_in(args, false)
    }

    /// `ask_for`; with `again` the hook may also let in a command that began before and stopped
    /// half way, as a test that repeats a stopped command does.
    fn ask_for_or_let_in(&self, args: &[&str], again: bool) -> io::Result<()> {
        let quote = |word: &str| format!("'{}'", word.replace('\'', "'\\''"));
        let line = ["devflow".to_owned()]
            .into_iter()
            .chain(args.iter().map(|word| quote(word)))
            .collect::<Vec<_>>()
            .join(" ");
        let (word, why) = try_answer(self, &shell(self, &line))?;
        let fine = word == "ask" || (again && word == "allow");
        assert!(fine, "the hook did not ask for {line}: {word}, {why}");
        Ok(())
    }

    /// Lets the hook ask for the command when it records an approval, so that the helpers below
    /// run it as an agent does after the developer said yes. Another command is left alone.
    pub fn asked_when_approving(&self, args: &[&str]) -> io::Result<()> {
        let words: Vec<&str> = args.iter().flat_map(|arg| arg.split_whitespace()).collect();
        let named = [
            ["product", "check"],
            ["plan", "check"],
            ["plan", "change"],
            ["epic", "start"],
            ["epic", "update"],
            ["epic", "cancel"],
        ];
        if words.len() > 2 && named.contains(&[words[0], words[1]]) && words.contains(&"--approved")
        {
            self.ask_for_or_let_in(args, true)?;
        }
        Ok(())
    }

    /// Runs devflow with a name for commits in a terminal of its own, in which `typed` is typed.
    pub fn devflow_in_terminal(&self, args: &[&str], typed: &str) -> io::Result<Output> {
        self.in_terminal(args, typed, "")
    }

    /// The same with the mark that the commands of an agent have.
    pub fn devflow_in_terminal_as_agent(&self, args: &[&str], typed: &str) -> io::Result<Output> {
        self.in_terminal(args, typed, "1")
    }

    /// The same as `devflow_in_terminal`, with more variables of the environment.
    pub fn devflow_in_terminal_with(
        &self,
        args: &[&str],
        typed: &str,
        env: &[(&str, String)],
    ) -> io::Result<Output> {
        self.in_terminal_with(args, typed, "", env)
    }

    fn in_terminal(&self, args: &[&str], typed: &str, mark: &str) -> io::Result<Output> {
        self.in_terminal_with(args, typed, mark, &[])
    }

    fn in_terminal_with(
        &self,
        args: &[&str],
        typed: &str,
        mark: &str,
        env: &[(&str, String)],
    ) -> io::Result<Output> {
        // Each line answers the next question: what is typed before a question is dropped.
        let steps: Vec<Step> = typed
            .split_inclusive('\n')
            .map(|line| Step {
                on: "",
                then: Then::Type(line),
            })
            .collect();
        self.steps_in_terminal(env!("CARGO_BIN_EXE_devflow"), args, &steps, mark, env)
    }

    /// Runs `program` in a terminal of its own and does the steps, one after the other.
    pub fn steps_in_terminal(
        &self,
        program: &str,
        args: &[&str],
        steps: &[Step],
        mark: &str,
        env: &[(&str, String)],
    ) -> io::Result<Output> {
        let mut command = self.command("script", &self.path);
        // The two systems have two programs with this name.
        if cfg!(target_os = "macos") {
            command.args(["-q", "/dev/null", program]).args(args);
        } else {
            let line = format!("'{program}' {}", args.join(" "));
            command.args(["-q", "-e", "-c", &line, "/dev/null"]);
        }
        for who in ["AUTHOR", "COMMITTER"] {
            command
                .env(format!("GIT_{who}_NAME"), "Test")
                .env(format!("GIT_{who}_EMAIL"), "test@example.com");
        }
        for (name, value) in env {
            command.env(name, value);
        }
        let mut child = command
            .env("CLAUDE_CODE_CHILD_SESSION", mark)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        // It stays open until the end: a closed one would be the end of the typed text too.
        let mut input = child.stdin.take();
        let mut screen = child.stdout.take();
        let mut shown = Vec::new();
        let mut seen = 0;
        let mut steps = steps.iter().peekable();
        let mut part = [0; 4096];
        while let Some(screen) = &mut screen {
            while let Some(step) = steps.peek()
                && let Some(end) = end_of(&shown[seen..], step.on)
            {
                seen += end;
                match step.then {
                    Then::Type(text) => {
                        if let Some(input) = &mut input {
                            input.write_all(text.as_bytes())?;
                        }
                    }
                    Then::Touch(file) => fs::write(self.path.join(file), "")?,
                }
                steps.next();
            }
            match screen.read(&mut part)? {
                0 => break,
                count => shown.extend_from_slice(&part[..count]),
            }
        }
        let mut output = child.wait_with_output()?;
        drop(input);
        output.stdout = shown;
        Ok(output)
    }

    /// Runs devflow in a terminal in which `early` was typed before it started, and does the steps
    /// afterwards. `.git/tty-before` and `.git/tty-after` hold the state of the terminal.
    pub fn devflow_typed_ahead(
        &self,
        args: &[&str],
        early: &str,
        steps: Vec<Step>,
        env: &[(&str, String)],
    ) -> io::Result<Output> {
        // The shell lives on after Ctrl-C, to write down the state of the terminal.
        let devflow = env!("CARGO_BIN_EXE_devflow");
        self.script(
            ".git/ahead.sh",
            &format!(
                "#!/bin/sh\ntrap : INT\nstty -g > .git/tty-before\necho READY\n\
                 until [ -e .git/go ]; do sleep 0.05; done\n'{devflow}' \"$@\"\ncode=$?\n\
                 stty -g > .git/tty-after\nexit $code\n"
            ),
        )?;
        let _ = fs::remove_file(self.path.join(".git/go"));
        let last = early.trim_end().lines().last().unwrap_or_default();
        let mut all = vec![
            Step {
                on: "READY",
                then: Then::Type(early),
            },
            // The terminal shows what was typed when it has it.
            Step {
                on: last,
                then: Then::Touch(".git/go"),
            },
        ];
        all.extend(steps);
        let script = self.path.join(".git/ahead.sh").display().to_string();
        self.steps_in_terminal(&script, args, &all, "", env)
    }

    /// Writes an executable script with its folder. A child process writes it: a file that this
    /// process holds open could not be run while another test starts a process.
    pub fn script(&self, path: &str, text: &str) -> io::Result<()> {
        let write = r#"mkdir -p "$(dirname "$1")" && printf %s "$2" > "$1" && chmod 755 "$1""#;
        let status = self
            .command("sh", &self.path)
            .args(["-c", write, "sh", path, text])
            .status()?;
        assert!(status.success(), "{path}: {status}");
        Ok(())
    }

    /// Makes a script the copy of devflow, with the note that devflow itself put it there.
    pub fn trusted_copy(&self, text: &str) -> io::Result<()> {
        let path = ".devflow/bin/devflow";
        self.script(path, text)?;
        let hash = self.git_answer(&["hash-object", "--no-filters", path])?;
        fs::write(self.path.join(".git/devflow/program"), hash)
    }

    /// A command in `dir` that sees nothing of the settings of the user.
    pub fn command(&self, program: &str, dir: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(dir)
            .env("DEVFLOW_HOME", &self.home)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            // git makes up no name from the machine, so a test that lacks one fails everywhere.
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "user.useConfigOnly")
            .env("GIT_CONFIG_VALUE_0", "true")
            // Never find a repository above the temporary folder.
            .env("GIT_CEILING_DIRECTORIES", &self.parent);
        // Set when the tests are started by a git hook.
        for name in [
            "DEVFLOW_HANDOVER",
            "CLAUDE_CODE_CHILD_SESSION",
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_PREFIX",
            "GIT_AUTHOR_NAME",
            "GIT_AUTHOR_EMAIL",
            "GIT_COMMITTER_NAME",
            "GIT_COMMITTER_EMAIL",
            "EMAIL",
        ] {
            command.env_remove(name);
        }
        command
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // A folder that stays behind must not hide the result of the test.
        let _ = fs::remove_dir_all(&self.path);
        let _ = fs::remove_dir_all(&self.home);
    }
}

/// Commits `find.sh`, which looks for a package in the folders above as Node does, and installs
/// that package in the working copy only.
pub fn install_a_package(dir: &TempDir) -> io::Result<()> {
    let find = "dir=$PWD\nuntil [ -d \"$dir/packages/left-pad\" ]; do\n  \
                [ \"$dir\" = / ] && exit 1\n  dir=$(dirname \"$dir\")\ndone\n";
    fs::write(dir.path().join("find.sh"), find)?;
    let mut ignore = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.path().join(".gitignore"))?;
    ignore.write_all(b"\npackages/\n")?;
    dir.commit_all()?;
    fs::create_dir_all(dir.path().join("packages/left-pad"))?;
    let found = dir.command("sh", dir.path()).arg("find.sh").status()?;
    assert!(found.success(), "the working copy has the package");
    Ok(())
}

/// Where the first `text`, or the first question for an empty one, ends in `shown`.
fn end_of(shown: &[u8], text: &str) -> Option<usize> {
    let one = [text];
    let wanted: &[&str] = if text.is_empty() { &QUESTIONS } else { &one };
    wanted
        .iter()
        .filter_map(|text| {
            let text = text.as_bytes();
            let at = shown.windows(text.len()).position(|part| part == text)?;
            Some(at + text.len())
        })
        .min()
}

#[test]
fn e25_t10_c1_a_test_project_without_a_name_for_commits_cannot_commit() -> io::Result<()> {
    let dir = TempDir::new("no-name-for-commits")?;
    dir.git(&["init", "--quiet"])?;
    let words = ["commit", "--quiet", "--allow-empty", "--message=one"];
    let refused = dir.command("git", dir.path()).args(words).output()?;
    assert!(!refused.status.success(), "{refused:?}");
    dir.name_the_committer()?;
    dir.git(&words)
}
