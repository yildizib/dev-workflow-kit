//! `devflow migrate all` without `--apply`: what would change in a project that is under way.
//! Nothing is written.

use std::fmt::Write;
use std::path::Path;

use super::existing::is_there;
use super::{InitError, Tools};
use crate::adapters::forges;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::forge::State;
use crate::core::kit::{self, CONFIG, INSTALL, WORK};
use crate::core::migrate::{self, Survey};

fn refused(text: &str) -> InitError {
    InitError::Refused(text.to_owned())
}

/// What the survey of a project under way found.
pub(super) struct Found {
    pub repository: Repository,
    pub tree: String,
    pub survey: Survey,
    pub obstacles: Vec<String>,
}

pub fn preview(dir: &Path) -> Result<String, InitError> {
    let found = inspect(dir)?;
    text(
        &found.repository,
        &found.tree,
        &found.survey,
        &found.obstacles,
    )
}

pub(super) fn describe(found: &Found) -> Result<String, InitError> {
    text(
        &found.repository,
        &found.tree,
        &found.survey,
        &found.obstacles,
    )
}

/// Surveys a project, and refuses one that `migrate all` is not for.
pub(super) fn inspect(dir: &Path) -> Result<Found, InitError> {
    let Some(repository) = Repository::find_any(dir)? else {
        return Err(refused(
            "this folder is not in a git repository. `devflow init` sets up a new project.",
        ));
    };
    let remote = repository.remote()?;
    let work = is_there(&repository, WORK, remote.as_deref())?;
    let has_devflow = [kit::VERSION, CONFIG]
        .iter()
        .try_fold(false, |found, path| {
            let on_work = match &work {
                Some(work) => repository.holds(work, path)?,
                None => false,
            };
            Ok::<_, InitError>(found || on_work || project_files::exists(&repository.root, path)?)
        })?;
    if has_devflow {
        return Err(refused(
            "this project has devflow already. `devflow migrate kit` renews its kit.",
        ));
    }
    if !repository.has_commits()? {
        return Err(refused(
            "this repository has no commits. `devflow init` sets up a new project.",
        ));
    }

    let tree = work.clone().unwrap_or_else(|| "HEAD".to_owned());
    let survey = migrate::survey(&repository.files_in(&tree)?);
    let obstacles = obstacles(&repository, work.is_some())?;
    let nothing = survey.plan_files.is_empty()
        && survey.old_kit.is_empty()
        && survey.moves.is_empty()
        && obstacles.is_empty();
    if nothing {
        return Err(refused(
            "there is no plan, no older layout and no obstacle to bring in. \
             `devflow init` sets devflow up in a project without a plan.",
        ));
    }
    Ok(Found {
        repository,
        tree,
        survey,
        obstacles,
    })
}

/// What stands in the way, one line each.
fn obstacles(repository: &Repository, has_develop: bool) -> Result<Vec<String>, InitError> {
    let mut found = Vec::new();
    if !repository.is_clean()? {
        found.push("there are changes that are not committed".to_owned());
    }
    if !has_develop {
        found.push(format!("there is no branch {WORK}"));
    }
    let odd: Vec<String> = repository
        .branches("")?
        .into_iter()
        .filter(|name| !migrate::is_known_branch(name))
        .collect();
    let mut asked = true;
    // Nothing names a tracker yet: the questions go to the first host of the registry.
    let host = forges::named_host(forges::of(&[]));
    for branch in odd {
        let pull = match asked {
            true => host.find_pull_request(&repository.root, &branch, None),
            false => Err(String::new()),
        };
        let note = match pull {
            Ok(Some(pull)) if pull.state == State::Open => {
                format!(
                    "it has the open pull request #{}, so it is not renamed",
                    pull.number
                )
            }
            Ok(_) => "it has no open pull request".to_owned(),
            Err(_) => {
                asked = false;
                format!(
                    "its pull request could not be asked ({} is not available)",
                    host.shown_name()
                )
            }
        };
        found.push(format!(
            "the branch {branch} has a name that devflow does not use; {note}"
        ));
    }
    Ok(found)
}

fn text(
    repository: &Repository,
    tree: &str,
    survey: &Survey,
    obstacles: &[String],
) -> Result<String, InitError> {
    let mut out = format!(
        "What `devflow migrate all` would do in {}. Nothing is changed by this.\n\nObstacles\n",
        repository.root.display()
    );
    match obstacles {
        [] => writeln!(out, "  none")?,
        _ => obstacles
            .iter()
            .try_for_each(|line| writeln!(out, "  {line}"))?,
    }
    writeln!(out, "\nPlan files found")?;
    match survey.plan_files.as_slice() {
        [] => writeln!(out, "  none")?,
        files => files
            .iter()
            .try_for_each(|file| writeln!(out, "  {file}"))?,
    }
    if !survey.old_kit.is_empty() {
        writeln!(out, "\nParts of an earlier kit, which stay where they are")?;
        survey
            .old_kit
            .iter()
            .try_for_each(|part| writeln!(out, "  {part}"))?;
    }
    writeln!(out, "\nThe kit, on the branch {INSTALL}")?;
    let tools = Tools::as_before().map_err(InitError::Refused)?;
    for file in kit::new_project(
        &tools.guides(),
        &crate::adapters::agents::ignored_files(),
        None,
    ) {
        let there = repository.holds(tree, file.path)?;
        let what = match (
            there,
            kit::with_devflow(
                file.path,
                "",
                &tools.guides(),
                &crate::adapters::agents::ignored_files(),
            )
            .is_some(),
        ) {
            (false, _) => "is written",
            (true, true) => "is there, and gets the part of devflow beside what it has",
            (true, false) => "is there and stays",
        };
        writeln!(out, "  {} {what}", file.path)?;
    }
    writeln!(
        out,
        "\nFolders of an older layout, moved with `git mv` on a branch for documents"
    )?;
    match survey.moves.as_slice() {
        [] => writeln!(out, "  none")?,
        moves => {
            for moved in moves {
                writeln!(
                    out,
                    "  {} -> {} ({} files)",
                    moved.from,
                    moved.to,
                    moved.files.len()
                )?;
                for clash in &moved.clashes {
                    writeln!(out, "    not moved, its new place is taken: {clash}")?;
                }
            }
        }
    }
    writeln!(
        out,
        "\nEverything else stays as it is: no plan file is deleted, overwritten or converted here. \
         The plan is converted by the agent, with your approval."
    )?;
    Ok(out)
}
