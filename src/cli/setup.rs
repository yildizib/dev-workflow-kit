//! `devflow setup check`: whether everything the flow needs is in place.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use super::Exit;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, CONFIG, FileError};
use crate::adapters::shell;
use crate::core::checks::{self, Setting};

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

/// Runs every configured command once. Each result is written as soon as it is known.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, SetupError> {
    let Repository { root, .. } = Repository::find(dir)?;
    let config = project_files::config(&root)?.ok_or(SetupError::NoConfiguration)?;

    writeln!(out, "Commands of {CONFIG}")?;
    let (mut failed, mut without_command) = (0, 0);
    if let Some(command) = &config.setup {
        start(out, "setup")?;
        failed += u32::from(!run(&root, command, out)?);
    }
    for (check, setting) in checks::settings(&config) {
        start(out, check.name())?;
        match setting {
            Setting::Command(command) => failed += u32::from(!run(&root, command, out)?),
            Setting::NotApplicable(reason) => writeln!(out, "not applicable: {reason}")?,
            Setting::Empty => {
                without_command += 1;
                writeln!(out, "empty")?;
            }
            Setting::Missing => {
                without_command += 1;
                writeln!(out, "missing")?;
            }
        }
    }

    writeln!(out)?;
    if failed == 0 && without_command == 0 {
        writeln!(out, "Everything is in place.")?;
        out.flush()?;
        return Ok(Exit::Passed);
    }
    if failed > 0 {
        writeln!(out, "Failed commands: {failed}. Their output is above.")?;
    }
    if without_command > 0 {
        writeln!(
            out,
            "Checks without a command: {without_command}. Fill them in under 'checks' in {CONFIG}; \
             a check this project does not have goes under 'not_applicable' with the reason."
        )?;
    }
    writeln!(
        out,
        "Next step: correct this and run `devflow setup check` again."
    )?;
    out.flush()?;
    Ok(Exit::Refused)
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
