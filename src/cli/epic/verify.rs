//! `devflow epic verify`: the medium QA on a frozen copy of the epic branch, and the proof of the
//! epic with its demo.

use std::io::Write;
use std::path::Path;

use super::review::{self, ready};
use crate::adapters::background::{EPIC_VERIFY_RUN, Slot, Standing};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::documents::{DocumentError, today};
use crate::cli::release::{Found, check_version};
use crate::cli::show;
use crate::cli::task::{OnEpic, Outcome, add_setup_row, changed_code, run_checks, seal, set_up};
use crate::cli::{Exit, epic::check_open};
use crate::core::kit::{CONFIG, WORK};
use crate::core::{criteria, release, version};
use crate::formats::config::{Check, Config, Stage};
use crate::formats::epic;
use crate::formats::plan::Fix;
use crate::formats::proof::{self, Proof, Row};
use crate::formats::tasks::{Criterion, ProofKind, Task};
use crate::formats::terms::Status;
use crate::formats::test_results::TestResult;

/// Starts the medium QA in the background. The copy of devflow that is the run does the checks.
pub fn verify(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    if on.epic.fix.is_some() {
        return Ok(Err(
            "this is a fix epic: `devflow fix verify` checks it.".to_owned()
        ));
    }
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
    let slot = slot(&repository)?;
    if !slot.is_run() {
        return start(&repository, &slot, &on, &code, out);
    }
    let held = slot.hold()?;
    let result = work(&repository, &on, &code, &commit, out);
    let (exit, summary) = match &result {
        Ok(Ok((Exit::Passed, summary))) => ("passed", summary.clone()),
        Ok(Ok((_, summary))) => ("refused", summary.clone()),
        Ok(Err(reason)) => ("stopped", reason.clone()),
        Err(error) => ("stopped", error.to_string()),
    };
    slot.end(held, exit, &code, &summary)?;
    result.map(|answer| answer.map(|(exit, _)| exit))
}

/// `devflow fix verify`: the checks of a task and the tests of every criterion on the fix branch,
/// in the foreground, and the proof of the epic. No medium QA: the full QA of the release covers it.
pub fn verify_fix(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    if on.epic.fix.is_none() {
        return Ok(Err(
            "this is not a fix epic: `devflow epic verify` checks an epic.".to_owned(),
        ));
    }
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
    // Without a release tag there is no number to count the hotfix from, so nothing is compared.
    let expected =
        release::next_patch(&repository.tags()?).filter(|_| on.epic.fix == Some(Fix::Hotfix));
    if let Some(expected) = expected {
        match check_version(&repository, &commit, &expected, "this branch")? {
            Ok(Found::Same) => {}
            Ok(Found::NotChecked) => writeln!(out, "{}", version::not_checked())?,
            Err(reason) => return Ok(Err(reason)),
        }
    }
    let answer = work(&repository, &on, &code, &commit, out)?;
    Ok(answer.map(|(exit, _)| exit))
}

/// Where the background run of the verify leaves its lock, its log and its result.
pub fn slot(repository: &Repository) -> Result<Slot, DocumentError> {
    let folder = repository.own_folder()?.join("devflow");
    Ok(Slot::new(&folder, "epic-verify", EPIC_VERIFY_RUN))
}

/// Starts the checks as a copy of devflow in the background and returns at once.
fn start(
    repository: &Repository,
    slot: &Slot,
    on: &OnEpic,
    code: &str,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let replaced = match slot.begin()? {
        Ok(replaced) => replaced,
        Err(seconds) => {
            return Ok(Err(format!(
                "a run of `devflow epic verify` has gone on for {}. `devflow status` says when it \
                 is done; what it writes is in {}.",
                elapsed(seconds),
                slot.log().display()
            )));
        }
    };
    let program = std::env::current_exe()?;
    if let Err(error) = slot.spawn(&program, &["epic", "verify"], &repository.root) {
        slot.abandon();
        return Err(error.into());
    }
    if replaced {
        writeln!(
            out,
            "The run before stopped half way and left no proof; this one starts anew."
        )?;
    }
    writeln!(
        out,
        "The checks of epic {} {} run in the background, on a frozen copy of the code {code:.12}.\n\n\
         Next step: `devflow status` says when they are done; what they write is in {}. Then the \
         proof is in {}.",
        on.epic.id,
        on.epic.name,
        slot.log().display(),
        project_files::epic_proof_file(&on.epic),
    )?;
    Ok(Ok(Exit::Passed))
}

/// What `devflow status` says about the background run of the verify; nothing when there was none.
/// A result counts only for the code it ran on.
pub fn standing(repository: &Repository) -> Result<String, DocumentError> {
    let slot = slot(repository)?;
    let log = slot.log().display().to_string();
    Ok(match slot.standing()? {
        Standing::Idle => String::new(),
        Standing::Running { seconds } => format!(
            "Epic verify: the checks have been running for {}. What they write is in {log}.\n",
            elapsed(seconds)
        ),
        Standing::Stopped { seconds } => format!(
            "Epic verify: the run stopped half way {} ago and wrote no proof. `devflow epic \
             verify` starts it anew.\n",
            elapsed(seconds)
        ),
        Standing::Done { note, .. } if note.is_empty() => {
            "Epic verify: the last run did not say which code it ran on, so it says nothing \
             about the code of now. `devflow epic verify` runs it again.\n"
                .to_owned()
        }
        Standing::Done { note, .. } if review::code(repository)?.as_deref() != Ok(&note) => {
            let short = &note[..note.len().min(12)];
            match review::code(repository)? {
                Ok(_) => format!(
                    "Epic verify: the last run is for older code ({short}), so it says nothing \
                     about the code of now. `devflow epic verify` runs it again.\n"
                ),
                Err(_) => format!(
                    "Epic verify: the last run is for the code {short}, and the code of now has \
                     changes that are not committed, so the two cannot be compared.\n"
                ),
            }
        }
        Standing::Done { exit, summary, .. } => match exit.as_str() {
            "passed" => format!(
                "Epic verify: the last run is for the code of now and is done: {summary}. The \
                 proof is written; commit it.\n"
            ),
            "refused" => format!(
                "Epic verify: the last run is for the code of now and is done: {summary}. The \
                 results are in the proof; what they say becomes tasks or is corrected, then \
                 `devflow epic verify` runs again.\n"
            ),
            _ => format!(
                "Epic verify: the last run stopped without a proof: {summary}. What it wrote is \
                 in {log}.\n"
            ),
        },
    })
}

/// How long, in words.
pub fn elapsed(seconds: u64) -> String {
    match seconds {
        0..=119 => format!("{seconds} seconds"),
        120..=7199 => format!("{} minutes", seconds / 60),
        _ => format!("{} hours", seconds / 3600),
    }
}

/// The content for which `setup:` ran last in the copy, in the git folder of the working copy.
const SET_UP: &str = "devflow/epic-setup";
/// What the log and the proof say of a setup that the copy does not need again.
const NOT_AGAIN: &str = "not run: the copy is as it was";

/// The checks and the proof. Gives the exit and a line for the result file.
fn work(
    repository: &Repository,
    on: &OnEpic,
    code: &str,
    commit: &str,
    out: &mut dyn Write,
) -> Result<Result<(Exit, String), String>, DocumentError> {
    let root = &repository.root;
    let content = repository.content(commit)?;
    let (folder, is_new) = repository.copy_in("epic", &content)?;
    let Some(config) = project_files::config(&folder)? else {
        return Ok(Err(format!("{CONFIG} does not exist.")));
    };
    writeln!(
        out,
        "The checks run on a frozen copy in {}",
        folder.display()
    )?;
    let own = repository.own_folder()?;
    let setup = if is_new || project_files::text(&own, SET_UP)?.as_deref() != Some(&*content) {
        // A setup that fails or is stopped leaves no content that counts as prepared.
        project_files::put(&own, SET_UP, "")?;
        if set_up(&folder, &config, out)? {
            project_files::put(&own, SET_UP, &content)?;
            "passed"
        } else {
            "failed"
        }
    } else {
        if config.setup.is_some() {
            show::start(out, "setup")?;
            writeln!(out, "{NOT_AGAIN}")?;
        }
        NOT_AGAIN
    };

    // A fix epic has no task branches: every task counts, and the checks are those of a task.
    let is_fix = on.epic.fix.is_some();
    let done: Vec<&Task> = on
        .tasks
        .iter()
        .filter(|task| is_fix || task.status == Status::Completed)
        .collect();
    // The criteria of the epic itself; an epic from before the rule has none.
    let (of_epic, _) = epic::read(on.epic.id, &on.epic_text);
    let needs_tests = done
        .iter()
        .flat_map(|task| &task.criteria)
        .any(|criterion| criterion.proof != ProofKind::Manual)
        || of_epic.iter().any(|criterion| !criterion.manual);
    // The end of an epic runs every check, whatever `when:` says.
    let stage = if is_fix { Stage::Task } else { Stage::Epic };
    // The work against `develop`: the command of `coverage` gets these files.
    let changed = changed_code(repository, Some(WORK), commit)?;
    let mut outcome = if setup == "failed" {
        // No check would say anything about the code.
        Outcome {
            problems: vec!["the setup command failed".to_owned()],
            is_stopped: true,
            ..Outcome::default()
        }
    } else {
        run_checks(&folder, &config, needs_tests, stage, &changed, out)?
    };
    add_setup_row(&mut outcome, &config, setup);
    let coverage = coverage_of(&config, &changed, &outcome);

    writeln!(out)?;
    let mut rows = Vec::new();
    for task in &done {
        for criterion in &task.criteria {
            let row = row(root, on, task, criterion, &outcome.tests)?;
            let id = criteria::id(on.epic.id, task.id, criterion.number);
            outcome.tell(&row, &id, out)?;
            rows.push(row);
        }
    }

    for criterion in &of_epic {
        let row = epic_row(on, criterion, &outcome.tests);
        let id = criteria::epic_id(on.epic.id, criterion.number);
        outcome.tell(&row, &id, out)?;
        rows.push(row);
    }

    // The checks may have taken a while.
    if review::code(repository)? != Ok(code.to_owned()) {
        return Ok(Err(
            "the code changed while the checks ran, so nothing is recorded. What a check writes \
             belongs into .gitignore."
                .to_owned(),
        ));
    }

    let proof = Proof {
        title: format!("{} {}", on.epic.id, on.epic.name),
        date: today(root)?,
        fingerprint: code.to_owned(),
        criteria: rows,
        checks: outcome.checks.clone(),
    };
    let reviewed = review::problem(repository, &on.epic, code)?;
    let mut text = proof::write_by("epic", &proof);
    text += &match outcome.problems.is_empty() {
        true => "\n## Result\n\nverified\n".to_owned(),
        false => format!(
            "\n## Result\n\nnot verified: {}\n",
            outcome.problems.join(", ")
        ),
    };
    text += &demo(
        on,
        &config,
        &proof,
        coverage.as_deref(),
        reviewed.as_deref(),
    );
    let file = project_files::epic_proof_file(&on.epic);
    project_files::put(root, &file, &text)?;
    seal::set(repository, &format!("{}-epic", on.epic.id), &file)?;
    let name = format!("{} {}", on.epic.id, on.epic.name);
    if outcome.problems.is_empty() {
        writeln!(
            out,
            "\nEpic {name} is verified. The proof is in {file}.\n\nNext step: commit {file}; {}",
            if is_fix {
                "then `devflow epic review`, and the developer ships the fix."
            } else {
                "the developer reads the demo in it and accepts the epic."
            }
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
    Ok(Ok(match outcome.problems.is_empty() {
        true => (Exit::Passed, "verified".to_owned()),
        false => (
            Exit::Refused,
            format!("not verified: {}", outcome.problems.join(", ")),
        ),
    }))
}

/// What the command of `coverage` was told, as a line for the demo. Its exit code decided: when
/// it failed, the check is a problem already.
fn coverage_of(config: &Config, changed: &[String], outcome: &Outcome) -> Option<String> {
    let is_passed = outcome
        .checks
        .iter()
        .any(|(name, result)| name == Check::Coverage.name() && result == "passed");
    is_passed.then(|| {
        format!(
            "the command passed with a threshold of {}% and {} changed files",
            config.values.coverage_threshold,
            changed.len()
        )
    })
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

/// The row of a criterion of the epic itself. A manual one stays open until `epic accept`.
fn epic_row(on: &OnEpic, criterion: &epic::Criterion, tests: &[TestResult]) -> Row {
    let label = criteria::epic_label(on.epic.id, criterion);
    let (tests, result) = if criterion.manual {
        (Vec::new(), "open")
    } else {
        match criteria::result(&criteria::epic_id(on.epic.id, criterion.number), tests) {
            criteria::Result::Green(tests) => (tests, "green"),
            criteria::Result::Red(tests) => (tests, "red"),
            criteria::Result::Empty => (Vec::new(), "empty"),
        }
    };
    Row {
        criterion: label,
        shows: criterion.text.clone(),
        tests: tests.into_iter().map(ToOwned::to_owned).collect(),
        result: result.to_owned(),
    }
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
    if let Some(command) = &config.setup {
        step += 1;
        text += &format!("{step}. Set it up: `{command}`\n");
    }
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
    let own = format!("{}-C", on.epic.id);
    let whole: Vec<&Row> = proof
        .criteria
        .iter()
        .filter(|row| row.criterion.contains("[epic]") || row.criterion.starts_with(&own))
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
