//! `devflow setup check`: whether everything the flow needs is in place.

use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::Exit;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::adapters::shell;
use crate::core::checks::{self, Setting};
use crate::core::kit::{self, CONFIG, GUIDE, HOOKS, SESSION};
use crate::formats::guide;

#[derive(Debug)]
pub enum SetupError {
    Git(GitError),
    File(FileError),
    NoConfiguration,
    NotRun { command: String, error: io::Error },
    Output(io::Error),
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::NoConfiguration => write!(
                f,
                "{CONFIG} does not exist. Run `devflow init` to set devflow up in this project."
            ),
            Self::NotRun { command, error } => write!(f, "`{command}` could not be run: {error}"),
            Self::Output(error) => write!(f, "the result could not be written: {error}"),
        }
    }
}

impl From<GitError> for SetupError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for SetupError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<io::Error> for SetupError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

/// Checks the files of the kit and runs every configured command once. Each result is written
/// as soon as it is known.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, SetupError> {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let config = project_files::config(root)?.ok_or(SetupError::NoConfiguration)?;

    writeln!(out, "Files")?;
    let mut in_order = report(out, "kit", &missing_files(&repository)?)?;
    in_order &= report(out, "ignored files", &ignored_files(&repository)?)?;
    in_order &= report(out, "references", &broken_references(root)?)?;
    start(out, "git hooks")?;
    let hooks = repository.hooks()?;
    if hooks == root.join(HOOKS) {
        writeln!(out, "switched on")?;
    } else {
        // Not a refusal: no version of devflow switches them on yet (E03).
        let hooks = hooks.strip_prefix(root).unwrap_or(&hooks);
        writeln!(
            out,
            "switched off: git looks in {}, not in {HOOKS}",
            hooks.display()
        )?;
    }

    writeln!(out, "\nCommands of {CONFIG}")?;
    let mut without_command = false;
    if let Some(command) = &config.setup {
        start(out, "setup")?;
        in_order &= run(root, command, out)?;
    }
    for (check, setting) in checks::settings(&config) {
        start(out, check.name())?;
        match setting {
            Setting::Command(command) => in_order &= run(root, command, out)?,
            Setting::NotApplicable(reason) => writeln!(out, "not applicable: {reason}")?,
            Setting::Empty => {
                without_command = true;
                writeln!(out, "empty")?;
            }
            Setting::Missing => {
                without_command = true;
                writeln!(out, "missing")?;
            }
        }
    }

    writeln!(out)?;
    if in_order && !without_command {
        writeln!(out, "Everything is in place.")?;
        out.flush()?;
        return Ok(Exit::Passed);
    }
    if without_command {
        writeln!(
            out,
            "An empty or missing check needs its command under 'checks' in {CONFIG}; \
             a check this project does not have goes under 'not_applicable' with the reason."
        )?;
    }
    writeln!(
        out,
        "Next step: correct what is failed, empty or missing, and run `devflow setup check` again."
    )?;
    out.flush()?;
    Ok(Exit::Refused)
}

/// Each with the command that brings it back.
fn missing_files(repository: &Repository) -> Result<Vec<String>, SetupError> {
    let mut problems = Vec::new();
    for file in kit::FILES {
        if !project_files::exists(&repository.root, file)? {
            let command = if repository.holds("HEAD", file)? {
                format!("git checkout HEAD -- {file}")
            } else {
                "devflow migrate kit".to_owned()
            };
            problems.push(format!("{file} is missing; `{command}` restores it"));
        }
    }
    Ok(problems)
}

fn ignored_files(repository: &Repository) -> Result<Vec<String>, SetupError> {
    let files = repository.tracked_but_ignored()?;
    let problem = |file: &PathBuf| {
        format!(
            "{file:?} is in git, but .gitignore names it; take it out with \
             `git rm --cached` or correct .gitignore"
        )
    };
    Ok(files.iter().map(problem).collect())
}

fn broken_references(root: &Path) -> Result<Vec<String>, SetupError> {
    let text = project_files::guide(root)?.unwrap_or_default();
    let mut problems = Vec::new();
    for guide::Reference { line, path } in guide::references(&text) {
        if path != SESSION && !project_files::exists(root, &path)? {
            problems.push(format!("{GUIDE}:{line}: {path} does not exist"));
        }
    }
    Ok(problems)
}

/// Gives whether there is no problem.
fn report(out: &mut dyn Write, name: &str, problems: &[String]) -> io::Result<bool> {
    start(out, name)?;
    let result = if problems.is_empty() {
        "passed"
    } else {
        "failed"
    };
    writeln!(out, "{result}")?;
    for problem in problems {
        writeln!(out, "    {problem}")?;
    }
    Ok(problems.is_empty())
}

/// Shows the name before the result, so that a slow command can be seen running.
fn start(out: &mut dyn Write, name: &str) -> io::Result<()> {
    write!(out, "  {name:15}  ")?;
    out.flush()
}

/// Gives whether the command passed.
fn run(root: &Path, command: &str, out: &mut dyn Write) -> Result<bool, SetupError> {
    let finished = shell::run(root, command).map_err(|error| SetupError::NotRun {
        command: command.to_owned(),
        error,
    })?;
    if finished.status.success() {
        writeln!(out, "passed")?;
        return Ok(true);
    }
    writeln!(out, "failed ({}): {command}", finished.status)?;
    for line in finished.output.split_inclusive(|byte| *byte == b'\n') {
        out.write_all(b"    ")?;
        out.write_all(line)?;
    }
    if !finished.output.is_empty() && !finished.output.ends_with(b"\n") {
        writeln!(out)?;
    }
    Ok(false)
}
