//! `devflow task verify`: runs the checks of a task and writes its proof.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use super::{Own, seal};
use crate::adapters::agents;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::adapters::shell;
use crate::cli::documents::{DocumentError, today};
use crate::cli::epic::check_open;
use crate::cli::{Exit, show};
use crate::core::checks::{self, Setting};
use crate::core::criteria::{self, Result as Evidence};
use crate::core::cycle;
use crate::core::kit::CONFIG;
use crate::core::{coverage, epic};
use crate::formats::config::{Check, Config, Stage};
use crate::formats::proof::{self, Proof, Row};
use crate::formats::review;
use crate::formats::tasks::{self, Criterion, ProofKind};
use crate::formats::terms::Status;
use crate::formats::test_results::{TestResult, lines};

/// How the checks ended.
#[derive(Default)]
pub struct Outcome {
    /// Each check with its result, for the proof.
    pub checks: Vec<(String, String)>,
    /// What is not as it should be, one text for each.
    pub problems: Vec<String>,
    pub tests: Vec<TestResult>,
    /// A check failed, so the ones after it did not run.
    pub is_stopped: bool,
}

impl Outcome {
    /// Shows the result of a criterion, and what is wrong with it.
    pub fn tell(&mut self, row: &Row, id: &str, out: &mut dyn Write) -> std::io::Result<()> {
        writeln!(out, "  {}  {}", row.criterion, row.result)?;
        let is_empty = row.result == "empty";
        if row.result == "red" {
            for test in &row.tests {
                writeln!(out, "    failed: {test}")?;
            }
        } else if !is_empty || self.is_stopped {
            // After a check that failed, a test that did not run says nothing about the criterion.
            return Ok(());
        }
        if is_empty {
            writeln!(out, "    {}", criteria::missing(id, &self.tests))?;
        }
        self.problems
            .push(format!("{} is {}", row.criterion, row.result));
        Ok(())
    }
}

pub fn verify(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let own = match Own::find(&repository)? {
        Ok(own) => own,
        Err(refused) => return Ok(Err(refused)),
    };
    let name = own.name();
    if !matches!(own.task.status, Status::InProgress | Status::Verified) {
        return Ok(Err(format!(
            "task {name} is {}; only a task that is in_progress is verified.",
            own.task.status
        )));
    }
    let Some(config) = project_files::config(root)? else {
        return Ok(Err(format!("{CONFIG} does not exist.")));
    };
    let mut shown = Vec::new();
    if !check_open(&repository, &mut shown)? {
        return Ok(Err(format!(
            "the documents of the epic have mistakes:\n\n{}",
            String::from_utf8_lossy(&shown)
        )));
    }
    let changed = names(&repository)?;
    if !changed.is_empty() {
        return Ok(Err(format!(
            "a proof is for committed code, and these files are not committed: {changed}. Commit \
             them, then run `devflow task verify` again."
        )));
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&commit)?;

    let needs_tests = own.task.criteria.iter().any(|c| c.proof == ProofKind::Task);
    // What the task changed; without its epic branch here, everything counts as changed.
    let base = repository.commit_of(&epic::branch(&own.epic))?;
    let files = changed_code(&repository, base.as_deref(), &commit)?;
    let mut outcome = run_checks(root, &config, needs_tests, Stage::Task, &files, out)?;

    writeln!(out)?;
    let mut rows = Vec::new();
    for criterion in &own.task.criteria {
        let row = row(&own, criterion, &outcome.tests);
        let id = criteria::id(own.epic.id, own.task.id, criterion.number);
        outcome.tell(&row, &id, out)?;
        rows.push(row);
    }

    // The checks may have taken a while.
    let changed = names(&repository)?;
    let now = repository.commit_of("HEAD")?;
    let same = match now {
        Some(now) => repository.fingerprint(&now)? == code,
        None => false,
    };
    if !same || !changed.is_empty() {
        let files = if changed.is_empty() {
            "the last commit"
        } else {
            &changed
        };
        return Ok(Err(format!(
            "the code changed while the checks ran, so nothing is recorded: {files}. What a check \
             writes belongs into .gitignore."
        )));
    }

    let proof = Proof {
        title: format!("{name} {}", own.task.name),
        date: today(root)?,
        fingerprint: code.to_string(),
        criteria: rows,
        checks: outcome.checks,
    };
    let file = project_files::proof_file(&own.epic, own.task.id);
    let mut text = proof::write(&proof);
    // The note of an earlier review stays, with a mark when it is for other code.
    let review = project_files::text(root, &file)?;
    if let Some(review) = review.as_deref().and_then(review::read) {
        text = review::with(&text, &review, &proof.fingerprint);
    }
    project_files::put(root, &file, &text)?;
    seal::set(&repository, &name, &file)?;
    let is_green = outcome.problems.is_empty();
    let text = marked(&own, is_green).map_err(|reason| {
        // `verified` and `in_progress` lead to each other, so this does not happen.
        DocumentError::Output(std::io::Error::other(reason))
    })?;
    if text != own.text {
        project_files::change(root, &own.file, &text)?;
    }
    if is_green {
        writeln!(
            out,
            "\nTask {name} is verified. The proof is in {file}.\n\nNext step: commit {file} and \
             {}; the proof stays valid until the code changes.",
            own.file
        )?;
    } else {
        writeln!(
            out,
            "\nTask {name} is not verified: {}. The results are in {file}.\n\nNext step: correct \
             that, commit it, and run `devflow task verify` again.",
            outcome.problems.join(", ")
        )?;
    }
    out.flush()?;
    Ok(Ok(if is_green {
        Exit::Passed
    } else {
        Exit::Refused
    }))
}

fn names(repository: &Repository) -> Result<String, DocumentError> {
    let files = repository.uncommitted_code()?;
    let files: Vec<_> = files
        .iter()
        .map(|file| file.display().to_string())
        .collect();
    Ok(files.join(", "))
}

/// Runs the command of `setup:` in a copy, so that the copy has what its own code asks for. Gives
/// `false` when it failed; a project without the command has nothing to bring.
pub fn set_up(root: &Path, config: &Config, out: &mut dyn Write) -> Result<bool, DocumentError> {
    let Some(command) = &config.setup else {
        return Ok(true);
    };
    show::start(out, "setup")?;
    let finished = shell::run(root, command, &[]).map_err(|error| {
        let command = command.to_owned();
        DocumentError::NotRun { command, error }
    })?;
    Ok(show::result(out, command, &finished)?)
}

/// The first row of the checks of a proof, when there is a `setup:`.
pub fn add_setup_row(outcome: &mut Outcome, config: &Config, result: &str) {
    if config.setup.is_some() {
        outcome
            .checks
            .insert(0, ("setup".to_owned(), result.to_owned()));
    }
}

/// Runs `setup:` and then the checks that run in `stage`. After a setup that failed no check
/// would say anything about the code, so none runs and the setup is the one problem.
pub fn run_prepared(
    root: &Path,
    config: &Config,
    stage: Stage,
    changed: &[String],
    out: &mut dyn Write,
) -> Result<Outcome, DocumentError> {
    let is_set_up = set_up(root, config, out)?;
    let mut outcome = match is_set_up {
        true => run_checks(root, config, false, stage, changed, out)?,
        false => Outcome::default(),
    };
    let result = if is_set_up { "passed" } else { "failed" };
    add_setup_row(&mut outcome, config, result);
    if !is_set_up {
        outcome.problems.push("setup failed".to_owned());
    }
    Ok(outcome)
}

/// The files of code of the commit `to` that differ from `from`, for the command of `coverage`;
/// every one when there is nothing to compare with. A file that is gone has nothing to measure.
pub fn changed_code(
    repository: &Repository,
    from: Option<&str>,
    to: &str,
) -> Result<Vec<String>, DocumentError> {
    let guides = agents::guide_files();
    let mut files = repository.files_in(to)?;
    if let Some(from) = from {
        let changed: BTreeSet<_> = repository.changed(from, to)?.into_iter().collect();
        files.retain(|file| changed.contains(Path::new(file)));
    }
    files.retain(|file| checks::is_code(Path::new(file), &guides));
    Ok(files)
}

/// Runs the checks that run in `stage`. After one that failed no other command runs. `changed`
/// are the files that the work changed, for the command of `coverage`; none when nothing is known.
pub fn run_checks(
    root: &Path,
    config: &Config,
    needs_tests: bool,
    stage: Stage,
    changed: &[String],
    out: &mut dyn Write,
) -> Result<Outcome, DocumentError> {
    let mut outcome = Outcome::default();
    for (check, setting) in checks::settings(config) {
        if !checks::runs_in(config, stage, check) {
            continue;
        }
        let name = check.name();
        show::start(out, name)?;
        let result = match setting {
            Setting::Command(_) if outcome.is_stopped => {
                writeln!(out, "not run")?;
                "not run".to_owned()
            }
            Setting::Command(command) => {
                let line = checks::command(config, check, command);
                let files: Vec<OsString> = match check {
                    Check::Coverage => changed
                        .iter()
                        .map(|file| coverage::argument(file).into())
                        .collect(),
                    _ => Vec::new(),
                };
                let finished = shell::run(root, &line, &files).map_err(|error| {
                    let command = command.to_owned();
                    DocumentError::NotRun { command, error }
                })?;
                let passed = show::result(out, command, &finished)?;
                if needs_tests && checks::proves(check) {
                    let said = String::from_utf8_lossy(&finished.output);
                    outcome.tests.extend(lines::read(&said));
                }
                outcome.is_stopped = !passed;
                if passed { "passed" } else { "failed" }.to_owned()
            }
            Setting::NotApplicable(reason) => {
                writeln!(out, "not applicable: {reason}")?;
                format!("not applicable: {reason}")
            }
            Setting::Empty | Setting::Missing => {
                writeln!(out, "no command in {CONFIG}")?;
                "without a command".to_owned()
            }
            Setting::Nothing(command) => {
                writeln!(out, "{}", checks::NOTHING.replace("{command}", command))?;
                "without a command".to_owned()
            }
        };
        if result == "failed" || result == "without a command" {
            outcome.problems.push(format!("{name} {result}"));
        }
        outcome.checks.push((name.to_owned(), result));
    }
    Ok(outcome)
}

fn row(own: &Own, criterion: &Criterion, tests: &[TestResult]) -> Row {
    let id = criteria::id(own.epic.id, own.task.id, criterion.number);
    let label = criteria::label(own.epic.id, own.task.id, criterion);
    let (tests, result) = match criterion.proof {
        ProofKind::Epic | ProofKind::Manual => (Vec::new(), "open"),
        ProofKind::Task => match criteria::result(&id, tests) {
            Evidence::Green(tests) => (tests, "green"),
            Evidence::Red(tests) => (tests, "red"),
            Evidence::Empty => (Vec::new(), "empty"),
        },
    };
    Row {
        criterion: label,
        shows: criterion.text.clone(),
        tests: tests.into_iter().map(ToOwned::to_owned).collect(),
        result: result.to_owned(),
    }
}

/// The tasks with the status and the ticks that the result allows.
fn marked(own: &Own, is_green: bool) -> Result<String, String> {
    let to = if is_green {
        Status::Verified
    } else {
        Status::InProgress
    };
    let mut text = own.text.clone();
    if own.task.status != to {
        text = cycle::move_task(&text, &own.tasks, own.task.id, to)?;
    }
    let proven = own
        .task
        .criteria
        .iter()
        .filter(|c| c.proof == ProofKind::Task);
    let lines: Vec<_> = proven.map(|criterion| criterion.line).collect();
    Ok(tasks::with_ticks(&text, &lines, is_green))
}
