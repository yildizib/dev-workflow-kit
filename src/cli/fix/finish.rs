//! `devflow fix finish`: a shipped hotfix comes back into `develop` and its branch goes.

use std::io::Write;
use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{forges, github, project_files};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::cli::epic::{cleanup, newest};
use crate::cli::release::connection;
use crate::cli::task::run_checks;
use crate::core::kit::{PLAN, WORK};
use crate::core::{checks, epic, fix, release};
use crate::formats::plan::{Epic, Fix};
use crate::formats::status_line::with_value;
use crate::formats::terms::Status;

/// Merges the hotfix branch into `develop` by a pull request with a merge commit, after the
/// checks of a task ran on the result of that merge, closes the issue, and then deletes the
/// branch. The tag stays. The epic is set to completed first.
pub fn finish(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let on = repository.branch.clone().unwrap_or_default();
    let plan = project_files::plan(root)?;
    // The epic may be completed already, when an earlier run stopped half way.
    let found = plan
        .iter()
        .flat_map(|plan| &plan.releases)
        .find_map(|release| {
            let epic = release.epics.iter().find(|epic| epic::branch(epic) == on)?;
            Some((release.version.clone(), epic.clone()))
        });
    let Some((version, epic)) = found else {
        return Ok(Err(
            "this is not the branch of a fix epic. `git switch hotfix/E<ID>-<topic>` goes back to it."
                .to_owned(),
        ));
    };
    match epic.fix {
        Some(Fix::Hotfix) => {}
        Some(Fix::Release) => {
            return Ok(Err(
                "a release fix is finished when it is shipped: `devflow fix ship` did it."
                    .to_owned(),
            ));
        }
        None => return Ok(Err("this is not a fix epic.".to_owned())),
    }
    if !repository.is_clean()? {
        return Ok(Err("there are changes that are not committed.".to_owned()));
    }
    let tag = release::tag(&version);
    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let shipped = match repository.commit_of(&format!("refs/tags/{tag}"))? {
        Some(tagged) => epic.status == Status::Completed || repository.is_before(&head, &tagged)?,
        None => false,
    };
    if !shipped {
        return Ok(Err(format!(
            "hotfix {version} is not shipped: {tag} is not on a commit that holds {on}. \
             `devflow fix ship {version}` comes first."
        )));
    }
    let (_, remote) = match connection(&repository)? {
        Ok(found) => found,
        Err(reason) => return Ok(Err(reason)),
    };
    if let Err(reason) = set_completed(&repository, &epic)? {
        return Ok(Err(reason));
    }
    let develop = match newest(&repository, WORK)? {
        Ok(develop) => develop,
        Err(reason) => return Ok(Err(reason)),
    };
    let mut done: Vec<String> = Vec::new();
    let stop = |done: &[String], reason: String| {
        let seen = match done.is_empty() {
            true => "Nothing was done on GitHub.".to_owned(),
            false => format!("Done: {}.", done.join(", ")),
        };
        Ok(Err(format!(
            "the hotfix is not finished: {reason}. {seen} Correct it and run `devflow fix finish` \
             again; what is done is not repeated."
        )))
    };
    let mut head = repository.commit_of("HEAD")?.unwrap_or_default();
    let mut number = None;
    let mut merge = develop.clone();
    if !repository.is_before(&head, &develop)? {
        let tree = match repository.merged_tree(&develop, &head)? {
            Some(tree) => tree,
            None => {
                // Both plans changed near the end: develop's plan with this release is the result.
                if let Err(reason) = bring_plan(&repository, &epic, &version, &develop)? {
                    return Ok(Err(reason));
                }
                head = repository.commit_of("HEAD")?.unwrap_or_default();
                match repository.merged_tree(&develop, &head)? {
                    Some(tree) => tree,
                    None => {
                        return Ok(Err(format!(
                            "{on} and {WORK} could not be brought together."
                        )));
                    }
                }
            }
        };
        let (folder, _) = repository.copy_in("fix-finish", &tree)?;
        let Some(checked) = project_files::config(&folder)? else {
            return Ok(Err("the merged result has no configuration.".to_owned()));
        };
        writeln!(
            out,
            "The checks of a task run on the result of the merge in {}",
            folder.display()
        )?;
        let outcome = run_checks(&folder, &checked, false, checks::of_a_task, out)?;
        if !outcome.problems.is_empty() {
            return Ok(Err(format!(
                "the merge of {on} into {WORK} does not pass its checks: {}. Nothing was changed \
                 on GitHub.",
                outcome.problems.join(", ")
            )));
        }
        if let Err(error) = repository.push_branch(&remote, &on) {
            return stop(&done, error.to_string());
        }
        done.push(format!("{on} is pushed"));
        let existing = match github::pull_request_into(root, &on, WORK) {
            Ok(found) => found.filter(|found| found.state != github::State::Closed),
            Err(reason) => {
                return stop(
                    &done,
                    format!("the pull request could not be looked up ({reason})"),
                );
            }
        };
        let pr = match &existing {
            Some(found) => found.number,
            None => {
                let title = format!("{}: Back into {WORK}", epic.id);
                let body = "The hotfix is shipped; its branch comes back into develop.\n";
                match github::create_pull_request(root, WORK, &on, &title, body) {
                    Ok(pr) => {
                        done.push(format!("pull request #{pr} is opened"));
                        pr
                    }
                    Err(reason) => {
                        return stop(
                            &done,
                            format!("the pull request could not be opened ({reason})"),
                        );
                    }
                }
            }
        };
        let already = matches!(&existing, Some(found) if found.state == github::State::Merged);
        if !already {
            let subject = format!("{}: Merge the hotfix into {WORK}", epic.id);
            if let Err(reason) = github::merge_pull_request(root, pr, &head, &subject, "") {
                return stop(
                    &done,
                    format!("pull request #{pr} could not be merged ({reason})"),
                );
            }
        }
        done.push(format!("pull request #{pr} is merged"));
        merge = match repository.fetch_branch(&remote, WORK) {
            Ok(commit) => commit,
            Err(error) => return stop(&done, error.to_string()),
        };
        if !repository.is_before(&head, &merge)? {
            return stop(&done, format!("the merge of #{pr} does not hold {on}"));
        }
        number = Some(pr);
    }
    // Only now, after both merges, the branch goes.
    match repository.commit_of(&format!("refs/heads/{WORK}"))? {
        Some(before) if repository.is_before(&before, &merge)? => {
            repository.move_branch(WORK, &merge, Some(&before))?;
        }
        Some(_) => {}
        None => repository.move_branch(WORK, &merge, None)?,
    }
    repository.switch(WORK)?;
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let forge = forges::of(&config.trackers);
    let report = cleanup(
        &repository,
        &epic,
        forge,
        &on,
        Some(&remote),
        &merge,
        number,
    );
    let by = number.map_or_else(String::new, |pr| format!(" by #{pr}"));
    writeln!(
        out,
        "\nHotfix {version} is finished: {on} is merged into {WORK}{by}, {merge:.7}.\n{report}The tag \
         {tag} stays."
    )?;
    Ok(Ok(Exit::Passed))
}

/// Writes `completed` for the epic on the fix branch, as a commit by devflow.
fn set_completed(
    repository: &Repository,
    epic: &Epic,
) -> Result<Result<(), String>, DocumentError> {
    if epic.status == Status::Completed {
        return Ok(Ok(()));
    }
    let root = &repository.root;
    let text = project_files::text(root, PLAN)?.unwrap_or_default();
    let Some(text) = with_value(&text, epic.line + 1, "status", "completed") else {
        return Ok(Err(
            "the status of the epic is not where the plan says it is.".to_owned(),
        ));
    };
    project_files::change(root, PLAN, &text)?;
    let message = format!("{}: Set the epic to completed", epic.id);
    repository.commit_as_devflow(&[PLAN], &message)?;
    Ok(Ok(()))
}

/// Merges `develop` into the fix branch, as a commit by devflow, with the plan of `develop` and
/// the release of this hotfix added to it, so that the merge into `develop` has no conflict.
fn bring_plan(
    repository: &Repository,
    epic: &Epic,
    version: &str,
    develop: &str,
) -> Result<Result<(), String>, DocumentError> {
    let ours = project_files::text(&repository.root, PLAN)?.unwrap_or_default();
    let Some(block) = fix::release_block(&ours, version) else {
        return Ok(Err(format!("the plan has no release {version}.")));
    };
    let Some(theirs) = repository.file_in(develop, PLAN)? else {
        return Ok(Err(format!("{WORK} has no plan ({PLAN}).")));
    };
    let text = fix::plan_with_block(&theirs, version, block);
    let message = format!("{}: Merge {WORK} into the hotfix", epic.id);
    match repository.merge_in_resolving(develop, &message, PLAN, &text)? {
        Ok(()) => Ok(Ok(())),
        Err(files) => Ok(Err(format!(
            "the hotfix and {WORK} have a conflict that is not only in the plan ({}). Nothing was \
             changed on GitHub. Resolve it, then run this again.",
            files.join(", ")
        ))),
    }
}
