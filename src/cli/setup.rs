//! `devflow setup check`: whether everything the flow needs is in place.

use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::Exit;
use super::hooks;
use super::plan;
use super::show::{self, report, start};
use crate::adapters::agents;
use crate::adapters::forges;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::adapters::shell;
use crate::core::checks::{self, Setting};
use crate::core::forge::HostFile;
use crate::core::kit::{self, CONFIG, WORK};
use crate::core::steps;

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
    in_order &= report(out, "references", &plan::broken_references(root)?)?;
    start(out, "git hooks")?;
    // Not a refusal: a hook manager can call devflow in a way that is not seen here.
    writeln!(out, "{}", hooks::state(&repository)?)?;
    let host_files = forges::of(&config.trackers).host_files();
    if !host_files.is_empty() {
        start(out, "host files")?;
        writeln!(out, "{}", missing_host_files(root, &host_files)?)?;
    }
    for adapter in agents::all() {
        writeln!(out, "  Agent {}", adapter.display_name())?;
        start(out, "agent hooks")?;
        writeln!(
            out,
            "{}",
            super::agents::state(&repository, adapter)
                .map_err(|error| SetupError::Output(io::Error::other(error.to_string())))?
        )?;
        if adapter.mark().is_none() {
            start(out, "agent terminal")?;
            match adapter.terminal_proof() {
                Some(proof) => writeln!(out, "{proof}")?,
                None => writeln!(
                    out,
                    "warning: {} sets no mark, and it is not shown that its commands do not come from an interactive terminal, so a step of the developer may not be refused to the agent",
                    adapter.display_name()
                )?,
            }
        }
        if let Some((label, line)) = adapter.version_line() {
            start(out, label)?;
            writeln!(out, "{line}")?;
        }
    }

    writeln!(out, "\nShipped files")?;
    match &config.package {
        Some(package) => {
            let gaps: Vec<String> = package
                .missing()
                .iter()
                .map(|gap| format!("not described: {gap}"))
                .collect();
            in_order &= report(out, "package", &gaps)?;
        }
        None => {
            start(out, "package")?;
            writeln!(out, "not set: no compiled files are shipped")?;
        }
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
            Setting::Command(command) => {
                // Nothing is known of a change here: the command gets no file.
                let line = checks::command(&config, check, command);
                in_order &= run(root, &line, out)?;
            }
            Setting::NotApplicable(reason) => writeln!(out, "not applicable: {reason}")?,
            Setting::Empty => {
                without_command = true;
                writeln!(out, "empty")?;
            }
            Setting::Nothing(command) => {
                without_command = true;
                writeln!(out, "{}", checks::NOTHING.replace("{command}", command))?;
            }
            Setting::Missing => {
                without_command = true;
                writeln!(out, "missing")?;
            }
        }
    }

    own_rules(out, &config.run)?;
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

/// Names the entries of the list `run` whose program devflow decides by its own rules: they have
/// no effect. Nothing is said when there is none, and it changes no result.
fn own_rules(out: &mut dyn Write, run: &[String]) -> io::Result<()> {
    let hosts = forges::programs();
    let lines: Vec<String> = run
        .iter()
        .filter_map(|entry| {
            let program = steps::decided_by_devflow(entry, &hosts)?;
            Some(format!(
                "{entry}: devflow decides `{program}` by its own rules, so this entry has no effect"
            ))
        })
        .collect();
    if lines.is_empty() {
        return Ok(());
    }
    writeln!(out, "\nList `run` of {CONFIG}")?;
    start(out, "run list")?;
    writeln!(out, "no effect")?;
    for line in lines {
        writeln!(out, "    {line}")?;
    }
    Ok(())
}

/// Each with the command that brings it back.
fn missing_files(repository: &Repository) -> Result<Vec<String>, SetupError> {
    let mut problems = Vec::new();
    for file in kit::files(&agents::guide_files()) {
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

/// Which of the files that the host of the project needs are not there. No refusal: without them
/// the packages of a release are built on this machine.
fn missing_host_files(root: &Path, files: &[HostFile]) -> Result<String, SetupError> {
    let mut missing = Vec::new();
    for file in files {
        if !project_files::exists(root, file.path)? {
            missing.push(file.path);
        }
    }
    Ok(match missing.is_empty() {
        true => "passed".to_owned(),
        false => format!(
            "not there: {}. The host builds the packages of a release with it. \
             `devflow migrate kit` writes it, when `trackers:` is set on {WORK}.",
            missing.join(", ")
        ),
    })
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

/// Gives whether the command passed. Without named files it checks the whole project.
fn run(root: &Path, command: &str, out: &mut dyn Write) -> Result<bool, SetupError> {
    let finished = shell::run(root, command, &[]).map_err(|error| SetupError::NotRun {
        command: command.to_owned(),
        error,
    })?;
    Ok(show::result(out, command, &finished)?)
}
