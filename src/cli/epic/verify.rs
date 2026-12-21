//! `devflow epic verify`: the medium QA on a frozen copy of the epic branch, and the proof of the
//! epic with its demo.

use std::io::Write;
use std::path::Path;

use super::review::{self, ready};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::documents::{DocumentError, today};
use crate::cli::task::{OnEpic, Outcome, run_checks, seal};
use crate::cli::{Exit, epic::check_open};
use crate::core::kit::{CONFIG, WORK};
use crate::core::{checks, coverage, criteria};
use crate::formats::config::{Check, Config};
use crate::formats::proof::{self, Proof, Row};
use crate::formats::tasks::{Criterion, ProofKind, Task};
use crate::formats::terms::Status;
use crate::formats::test_results::TestResult;

pub fn verify(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let mut shown = Vec::new();
    if !check_open(&repository, &mut shown)? {
        return Ok(Err(format!(
            "the documents of the epic have mistakes:\n\n{}",
            String::from_utf8_lossy(&shown)
        )));
    }
    let code = match review::code(&repository)? {
        Ok(code) => code,
        Err(reason) => return Ok(Err(reason.replace("a review", "a proof"))),
    };
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let (folder, is_new) = repository.copy_in("epic", &repository.content(&commit)?)?;
    let Some(config) = project_files::config(&folder)? else {
        return Ok(Err(format!("{CONFIG} does not exist.")));
    };
    writeln!(
        out,
        "The checks run on a frozen copy in {}",
        folder.display()
    )?;
    if is_new && let Some(command) = &config.setup {
        let finished = crate::adapters::shell::run(&folder, command, &[]).map_err(|error| {
            DocumentError::NotRun {
                command: command.clone(),
                error,
            }
        })?;
        if !crate::cli::show::result(out, command, &finished)? {
            return Ok(Err(
                "the setup command failed, so nothing could be checked.".to_owned(),
            ));
        }
    }

    let done: Vec<&Task> = on
        .tasks
        .iter()
        .filter(|task| task.status == Status::Completed)
        .collect();
    let needs_tests = done
        .iter()
        .flat_map(|task| &task.criteria)
        .any(|criterion| criterion.proof != ProofKind::Manual);
    let mut outcome = run_checks(&folder, &config, needs_tests, |_| true, out)?;

    let changed = repository.changed(WORK, &commit)?;
    let changed: Vec<String> = changed
        .iter()
        .filter(|file| checks::is_code(file))
        .map(|file| file.display().to_string())
        .collect();
    let coverage = coverage_of(&folder, &config, &changed, &mut outcome)?;

    writeln!(out)?;
    let mut rows = Vec::new();
    for task in &done {
        for criterion in &task.criteria {
            let row = row(root, &on, task, criterion, &outcome.tests)?;
            writeln!(out, "  {}  {}", row.criterion, row.result)?;
            for test in row.tests.iter().filter(|_| row.result == "red") {
                writeln!(out, "    failed: {test}")?;
            }
            if row.result == "red" || row.result == "empty" {
                outcome
                    .problems
                    .push(format!("{} is {}", row.criterion, row.result));
            }
            rows.push(row);
        }
    }

    // The checks may have taken a while.
    if review::code(&repository)? != Ok(code.clone()) {
        return Ok(Err(
            "the code changed while the checks ran, so nothing is recorded. What a check writes \
             belongs into .gitignore."
                .to_owned(),
        ));
    }

    let proof = Proof {
        title: format!("{} {}", on.epic.id, on.epic.name),
        date: today(root)?,
        fingerprint: code.clone(),
        criteria: rows,
        checks: outcome.checks.clone(),
    };
    let reviewed = review::problem(&repository, &on.epic, &code)?;
    let mut text = proof::write_by("epic", &proof);
    text += &match outcome.problems.is_empty() {
        true => "\n## Result\n\nverified\n".to_owned(),
        false => format!(
            "\n## Result\n\nnot verified: {}\n",
            outcome.problems.join(", ")
        ),
    };
    text += &demo(
        &on,
        &config,
        &proof,
        coverage.as_deref(),
        reviewed.as_deref(),
    );
    let file = project_files::epic_proof_file(&on.epic);
    project_files::put(root, &file, &text)?;
    seal::set(&repository, &format!("{}-epic", on.epic.id), &file)?;
    let name = format!("{} {}", on.epic.id, on.epic.name);
    if outcome.problems.is_empty() {
        writeln!(
            out,
            "\nEpic {name} is verified. The proof is in {file}.\n\nNext step: commit {file}; the \
             developer reads the demo in it and accepts the epic."
        )?;
    } else {
        writeln!(
            out,
            "\nEpic {name} is not verified: {}. The results are in {file}.\n\nNext step: each \
             failure becomes a task of the epic (`devflow epic update`), or is corrected, then \
             `devflow epic verify` runs again.",
            outcome.problems.join(", ")
        )?;
    }
    out.flush()?;
    Ok(Ok(if outcome.problems.is_empty() {
        Exit::Passed
    } else {
        Exit::Refused
    }))
}

/// The coverage of the changed files, as a line for the demo. A shortfall is a problem.
fn coverage_of(
    folder: &Path,
    config: &Config,
    changed: &[String],
    outcome: &mut Outcome,
) -> Result<Option<String>, DocumentError> {
    let Some(report) = config.results.coverage.as_deref() else {
        return Ok(None);
    };
    if !outcome
        .checks
        .iter()
        .any(|(name, result)| name == Check::Coverage.name() && result == "passed")
    {
        return Ok(None);
    }
    let text = project_files::text(folder, report)?.unwrap_or_default();
    let threshold = config.values.coverage_threshold;
    Ok(Some(match coverage::of_files(&text, changed) {
        None => {
            "the report names none of the changed files, so there is nothing to reach".to_owned()
        }
        Some((reached, counted)) => {
            if let Some(problem) = coverage::problem(reached, counted, threshold) {
                outcome.problems.push(problem.clone());
                problem
            } else {
                format!(
                    "the tests reach {reached} of {counted} lines of the changed code, and the \
                     threshold is {threshold}%"
                )
            }
        }
    }))
}

fn row(
    root: &Path,
    on: &OnEpic,
    task: &Task,
    criterion: &Criterion,
    tests: &[TestResult],
) -> Result<Row, DocumentError> {
    let id = criteria::id(on.epic.id, task.id, criterion.number);
    let label = criteria::label(on.epic.id, task.id, criterion);
    let (tests, result) = match criterion.proof {
        // The developer answered it when the task was finished.
        ProofKind::Manual => {
            let file = project_files::proof_file(&on.epic, task.id);
            let proof = project_files::text(root, &file)?.unwrap_or_default();
            match proof::result(&proof, &label) {
                Some("yes") => (Vec::new(), "yes"),
                _ => (Vec::new(), "open"),
            }
        }
        ProofKind::Task | ProofKind::Epic => match criteria::result(&id, tests) {
            criteria::Result::Green(tests) => (tests, "green"),
            criteria::Result::Red(tests) => (tests, "red"),
            criteria::Result::Empty => (Vec::new(), "empty"),
        },
    };
    Ok(Row {
        criterion: label,
        shows: criterion.text.clone(),
        tests: tests.into_iter().map(ToOwned::to_owned).collect(),
        result: result.to_owned(),
    })
}

/// The part of the proof that a person follows: how to start it, what was tried and what came
/// out.
fn demo(
    on: &OnEpic,
    config: &Config,
    proof: &Proof,
    coverage: Option<&str>,
    review: Option<&str>,
) -> String {
    let command = |check: Check| {
        config
            .commands
            .get(&check)
            .filter(|command| !command.is_empty())
    };
    let mut text = format!(
        "\n## Demo\n\nHow to start it, on a clean copy of the epic:\n\n1. `git switch {}`; the \
         code has the fingerprint {}.\n",
        crate::core::epic::branch(&on.epic),
        proof.fingerprint
    );
    let mut step = 1;
    for (check, what) in [
        (Check::Build, "Build it"),
        (Check::EndToEnd, "Run the whole suite"),
    ] {
        if let Some(command) = command(check) {
            step += 1;
            text += &format!("{step}. {what}: `{command}`\n");
        }
    }
    text += "\nWhat was tried, for each criterion that shows the epic as a whole:\n\n";
    let whole: Vec<&Row> = proof
        .criteria
        .iter()
        .filter(|row| row.criterion.contains("[epic]"))
        .collect();
    if whole.is_empty() {
        text +=
            "- no criterion is marked `[epic]`; every criterion of the tasks ran again above.\n";
    }
    for row in whole {
        text += &format!("- {}: {}: {}\n", row.criterion, row.shows, row.result);
        for test in &row.tests {
            text += &format!("  - `{test}`\n");
        }
    }
    text += "\nWhat came out:\n\n";
    for (name, result) in &proof.checks {
        text += &format!("- {name}: {result}\n");
    }
    if let Some(coverage) = coverage {
        text += &format!("- coverage of the changed code: {coverage}\n");
    }
    text += &match review {
        None => "\nThe review of the epic is complete for this code.\n".to_owned(),
        Some(why) => format!("\nThe review of the epic is not complete: {why}.\n"),
    };
    text
}
