//! `devflow migrate all --apply`: brings a project that is under way into devflow, after the
//! developer said yes. The moved files go through a branch for documents, the kit through the
//! branch of `devflow init`. No plan file is deleted, overwritten or converted.

use std::fmt::Write;
use std::fs;
use std::path::Path;

use super::survey::{Found, inspect};
use super::{InitError, Tools, existing};
use crate::adapters::git::{self, Repository};
use crate::adapters::terminal;
use crate::core::kit::{LAYOUT, WORK};
use crate::core::migrate::Survey;

/// The line that marks an old plan file, when the developer agrees to it.
const HISTORY: &str = "> Kept as history: this was written before devflow. \
                       The plan of devflow is in docs/plan/.\n\n";

fn refused(text: String) -> InitError {
    InitError::Refused(text)
}

fn asked(question: &str) -> Result<bool, InitError> {
    let answer = terminal::ask(question).map_err(|error| refused(error.to_string()))?;
    Ok(answer == "yes")
}

pub fn apply(dir: &Path) -> Result<String, InitError> {
    let found = inspect(dir)?;
    let repository = &found.repository;
    if !is_root(dir, repository) {
        return Err(InitError::NotAtRoot {
            root: repository.root.clone(),
        });
    }
    if !repository.is_clean()? {
        return Err(InitError::Changes);
    }
    let remote = repository.remote()?;
    if existing::is_there(repository, LAYOUT, remote.as_deref())?.is_some() {
        return Err(refused(format!(
            "the branch {LAYOUT} exists already. Merge it into {WORK}, or delete it, and run \
             `devflow migrate all --apply` again."
        )));
    }
    let moves = moves_of(&found.survey);
    print!("{}", super::survey::describe(&found)?);
    if !asked("\nBring this project into devflow as described? Type yes to go on: ")? {
        return Ok("Nothing was changed.\n".to_owned());
    }
    let marks = !found.survey.plan_files.is_empty()
        && asked(
            "Put the line that says \"kept as history\" at the top of each plan file? \
             Type yes to do it, anything else leaves the plan files as they are: ",
        )?;

    git::can_commit(&repository.root)?;
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    let mut layout = None;
    if !moves.is_empty() || marks {
        let start = existing::is_there(repository, WORK, remote.as_deref())?;
        let start = start.unwrap_or_else(|| "HEAD".to_owned());
        if let Err(error) = move_files(repository, &start, &found, &moves, marks) {
            return Err(undo(repository, &before, error));
        }
        layout = Some(moves.len());
    }
    let tools = Tools::as_before().map_err(InitError::Refused)?;
    let kit = match existing::run(repository, &tools) {
        Ok(text) => text,
        Err(error) => return Err(undo(repository, &before, error)),
    };
    let mut out = kit;
    if let Some(count) = layout {
        writeln!(
            out,
            "\nThe files of the older layout: {count} moved with `git mv` on the branch \
             {LAYOUT}, one commit, from {WORK}. Push it, and merge it into {WORK} by squash \
             through a pull request of its own."
        )?;
    }
    writeln!(
        out,
        "The plan files are as they were. The agent converts the plan, with your approval, by \
         the rules in docs/commands.md."
    )?;
    Ok(out)
}

fn is_root(dir: &Path, repository: &Repository) -> bool {
    let real = |path: &Path| fs::canonicalize(path).ok();
    real(dir).is_some() && real(dir) == real(&repository.root)
}

/// The files that move, as `(from, to)`. A file whose new place is taken stays.
fn moves_of(survey: &Survey) -> Vec<(String, String)> {
    let mut moves = Vec::new();
    for moved in &survey.moves {
        for file in &moved.files {
            if !moved.clashes.contains(file) {
                moves.push((
                    file.clone(),
                    format!("{}{}", moved.to, &file[moved.from.len()..]),
                ));
            }
        }
    }
    moves
}

/// One commit on the branch for the layout.
fn move_files(
    repository: &Repository,
    start: &str,
    found: &Found,
    moves: &[(String, String)],
    marks: bool,
) -> Result<(), InitError> {
    repository.start_branch(LAYOUT, start)?;
    let mut changed = Vec::new();
    for (from, to) in moves {
        repository.move_file(from, to)?;
        changed.push(to.as_str());
    }
    let mut marked = Vec::new();
    if marks {
        for file in &found.survey.plan_files {
            let now = moves
                .iter()
                .find(|(from, _)| from == file)
                .map_or(file.as_str(), |(_, to)| to.as_str());
            if now.ends_with(".md") {
                marked.push(now.to_owned());
            }
        }
        for path in &marked {
            let file = repository.root.join(path);
            let old = fs::read_to_string(&file)
                .map_err(|error| refused(format!("{path} cannot be read: {error}")))?;
            fs::write(&file, format!("{HISTORY}{old}"))
                .map_err(|error| refused(format!("{path} cannot be written: {error}")))?;
        }
    }
    changed.extend(marked.iter().map(String::as_str));
    if changed.is_empty() {
        return Err(refused("there is nothing to move.".to_owned()));
    }
    repository.commit(&changed, "Move the files of the older layout")?;
    Ok(())
}

/// Takes the branch for the layout back, and says what could not be.
fn undo(repository: &Repository, before: &str, error: InitError) -> InitError {
    let mut left = Vec::new();
    let made = [LAYOUT.to_owned()];
    let exists = repository
        .commit_of(&format!("refs/heads/{LAYOUT}"))
        .ok()
        .flatten()
        .is_some();
    if exists
        && (repository.discard_changes().is_err() || repository.go_back(before, &made).is_err())
    {
        left.push(LAYOUT.into());
    }
    super::with_left(error, left)
}
