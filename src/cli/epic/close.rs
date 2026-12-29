//! `devflow epic close`: the accepted epic goes into `develop` as one unit.

use std::path::Path;

use super::review::{self, ready};
use crate::adapters::git::{self, Repository};
use crate::adapters::{agent, forges, project_files};
use crate::cli::documents::{Answer, DocumentError};
use crate::cli::secrets;
use crate::cli::task::{self, seal};
use crate::core::connection::Connection;
use crate::core::epic as rules;
use crate::core::forge::{self, Forge, PullRequest, State};
use crate::core::kit::{PLAN, WORK};
use crate::core::message::{self, is_tag};
use crate::formats::plan::Epic;
use crate::formats::status_line::with_value;
use crate::formats::terms::Status;
use crate::formats::{epic as epic_file, proof};

/// Why the epic cannot close for this code, in the words of what to run again; `None` when the
/// review, the proof and the acceptance are all for it.
fn stale(
    repository: &Repository,
    epic: &Epic,
    code: &str,
) -> Result<Option<String>, DocumentError> {
    let root = &repository.root;
    let mut reasons = Vec::new();
    let mut again = Vec::new();
    if let Some(problem) = review::problem(repository, epic, code)? {
        reasons.push(format!("the review is not complete ({problem})"));
        again.push("`devflow epic review`");
    }
    let file = project_files::epic_proof_file(epic);
    let text = project_files::text(root, &file)?;
    let seal = format!("{}-epic", epic.id);
    let verified = match &text {
        None => Some("there is no proof"),
        Some(text) if proof::fingerprint(text) != Some(code) => Some("the proof is for other code"),
        Some(_) if !seal::holds(repository, &seal, &file)? => {
            Some("the proof is not as devflow wrote it on this computer")
        }
        Some(text) if !proof::is_verified(text) => Some("the proof is not green"),
        Some(_) => None,
    };
    if let Some(why) = verified {
        reasons.push(why.to_owned());
        again.push("`devflow epic verify`");
    }
    let accepted =
        verified.is_none() && text.as_deref().and_then(proof::accepted_code) == Some(code);
    if !accepted {
        reasons.push("the developer has not accepted this code".to_owned());
        again.push("`devflow epic accept`");
    }
    if reasons.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "the epic cannot close: {}. Run, in this order, and commit the proofs: {}.",
        reasons.join("; "),
        again.join(", ")
    )))
}

/// The epic of the checked-out branch that says `completed` and is not in `develop` yet: an
/// earlier `devflow epic close` stopped after it wrote that.
fn unmerged(repository: &Repository) -> Result<Option<Epic>, DocumentError> {
    let branch = repository.branch.as_deref().unwrap_or_default();
    let Some(plan) = project_files::plan(&repository.root)? else {
        return Ok(None);
    };
    let epics = plan.releases.iter().flat_map(|release| &release.epics);
    let mut found = epics.filter(|epic| epic.status == Status::Completed);
    let Some(epic) = found.find(|epic| rules::branch(epic) == branch) else {
        return Ok(None);
    };
    match repository.commit_of("HEAD")? {
        Some(head) if !repository.is_in(&head, WORK)? => Ok(Some(epic.clone())),
        _ => Ok(None),
    }
}

pub fn close(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let branch = repository.branch.clone().unwrap_or_default();
    let resumed = unmerged(&repository)?;
    let epic = match &resumed {
        Some(epic) => epic.clone(),
        None => match ready(&repository)? {
            Ok(on) => on.epic,
            Err(reason) => return Ok(Err(reason)),
        },
    };
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them, then close the epic."
                .to_owned(),
        ));
    }
    let Some(develop) = repository.commit_of(&format!("refs/heads/{WORK}"))? else {
        return Ok(Err(format!(
            "there is no branch {WORK} to merge the epic into."
        )));
    };
    let name = format!("{} {}", epic.id, epic.name);
    let code = match review::code(&repository)? {
        Ok(code) => code,
        Err(reason) => return Ok(Err(reason.replace("a review", "a close"))),
    };
    if let Some(why) = stale(&repository, &epic, &code)? {
        return Ok(Err(why));
    }
    if !repository.is_before(&develop, "HEAD")? {
        let message = format!("{}: Take {WORK} in", epic.id);
        if let Err(error) = repository.merge_in(WORK, &message) {
            return Ok(Err(format!(
                "{WORK} could not be taken into {branch} ({error}). Nothing was changed. Merge it \
                 yourself, then run the review, the verify and the accept again."
            )));
        }
        let now = match review::code(&repository)? {
            Ok(now) => now,
            Err(reason) => return Ok(Err(reason)),
        };
        if now != code {
            return Ok(Err(format!(
                "{WORK} had moved and brought code, which is merged into {branch} now. Run, in \
                 this order, and commit the proofs: `devflow epic review`, `devflow epic verify`, \
                 `devflow epic accept`."
            )));
        }
    }
    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let new = repository.blobs_since(&head, &develop)?;
    if let Some(found) = secrets::committed(&repository, "HEAD", &new)? {
        return Ok(Err(found));
    }
    git::can_commit(root)?;
    let texts = repository.log("%B", &develop, &head)?;
    let trailers = task::trailers(&texts);
    if agent::is_running() && !trailers.lines().any(is_tag) {
        return Ok(Err(message::Refused::Tag.to_string()));
    }
    let with = |subject: &str| match trailers.is_empty() {
        true => subject.to_owned(),
        false => format!("{subject}\n\n{trailers}"),
    };

    let last = match resumed {
        Some(_) => head,
        None => {
            let text = project_files::text(root, PLAN)?.unwrap_or_default();
            let Some(text) = with_value(&text, epic.line + 1, "status", "completed") else {
                return Ok(Err(format!(
                    "the status of {name} is not where {PLAN} says it is."
                )));
            };
            let content = repository.content_with(&head, &[(PLAN, &text)])?;
            let message = with(&format!("{}: Set the epic to completed", epic.id));
            let last = repository.commit_content(&content, &head, &message)?;
            repository.move_branch(&branch, &last, Some(&head))?;
            project_files::change(root, PLAN, &text)?;
            repository.stage(PLAN)?;
            last
        }
    };

    let config = project_files::config(root)?.unwrap_or_default();
    let remote = repository.remote()?;
    let (forge, connection) = forges::connect(&repository, &config)?;
    let connected = connection.is_connected();
    let subject = format!("{name}: Merge the epic into {WORK}");
    let (merge, pull_request) = match (connected, &remote) {
        (true, Some(remote)) => {
            match on_the_host(
                &repository,
                &epic,
                forge,
                remote,
                &develop,
                &last,
                &with(&subject),
            )? {
                Ok(done) => done,
                Err(reason) => return Ok(Err(reason)),
            }
        }
        _ => {
            let merge = repository.merge_commit(&last, &[&develop, &last], &with(&subject))?;
            repository.move_branch(WORK, &merge, Some(&develop))?;
            (merge, None)
        }
    };
    repository.switch(WORK)?;
    let report = cleanup(
        &repository,
        &epic,
        forge,
        &branch,
        remote.as_deref(),
        &merge,
        pull_request,
    );
    let push = match (&remote, pull_request) {
        (Some(remote), None) if matches!(connection, Connection::Offline(_)) => format!(
            "\n{} did not answer, so the merge exists only here. Next step: push the merge \
             commit to a branch (`git push {remote} {WORK}:refs/heads/{branch}`), open a pull \
             request from it into {WORK} and merge it with a merge commit. A push of {WORK} \
             itself is refused where {WORK} is guarded.\n",
            forge.shown_name()
        ),
        (Some(remote), None) => format!("\nNext step: `git push {remote} {WORK}`.\n"),
        _ => String::new(),
    };
    Ok(Ok(format!(
        "Epic {name} is merged into {WORK}: {merge:.7}.\n{report}{push}"
    )))
}

/// Pushes the branch, opens the pull request into `develop` and merges it with a merge commit,
/// then brings that commit here. A step that is done stays done, and the same command goes on.
fn on_the_host(
    repository: &Repository,
    epic: &Epic,
    forge: &dyn Forge,
    remote: &str,
    develop: &str,
    last: &str,
    message: &str,
) -> Result<Result<(String, Option<u64>), String>, DocumentError> {
    let root = &repository.root;
    let branch = rules::branch(epic);
    let mut done: Vec<String> = Vec::new();
    let stop = |done: &[String], reason: String| {
        let seen = match done.is_empty() {
            true => format!("Nothing was done on {}.", forge.shown_name()),
            false => format!("On {}: {}.", forge.shown_name(), done.join(", ")),
        };
        Ok(Err(format!(
            "the epic is not merged: {reason}. {seen} Correct it and run `devflow epic close` \
             again; what is done is not repeated."
        )))
    };
    if let Err(error) = repository.push_branch(remote, &branch) {
        return stop(&done, error.to_string());
    }
    done.push(format!("{branch} is pushed"));
    if repository.remote_commit(remote, WORK)?.is_none() {
        return stop(&done, format!("{WORK} is not on {remote}"));
    }
    let existing = match forge.find_pull_request(root, &branch, None) {
        Ok(found) => found.filter(|found| found.state != State::Closed),
        Err(reason) => {
            return stop(
                &done,
                format!("the pull request could not be looked up ({reason})"),
            );
        }
    };
    let number = match &existing {
        Some(found) => found.number,
        None => {
            let title = format!("{} {}", epic.id, epic.name);
            let file = format!("{}/epic.md", project_files::epic_folder(epic));
            let about = project_files::text(root, &file)?.unwrap_or_default();
            let criteria = epic_file::criteria(&about);
            let list = match criteria.is_empty() {
                true => String::new(),
                false => format!("\n## Epic criteria\n\n{}\n", criteria.join("\n")),
            };
            let body = format!(
                "Goal: {}\n\nThe epic was accepted by the developer.\n{list}",
                epic.goal
            );
            match forge.create_pull_request(root, WORK, &branch, &title, &body) {
                Ok(number) => {
                    done.push(format!("pull request #{number} is opened"));
                    number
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
    let (subject, body) = message.split_once("\n\n").unwrap_or((message, ""));
    let merged = match existing {
        Some(PullRequest {
            state: State::Merged,
            ..
        }) => Ok(()),
        _ => forge.merge_pull_request(root, number, last, subject, body),
    };
    if let Err(reason) = merged {
        return stop(
            &done,
            format!("pull request #{number} could not be merged ({reason})"),
        );
    }
    done.push(format!("pull request #{number} is merged"));
    let fetched = match repository.fetch_branch(remote, WORK) {
        Ok(commit) => commit,
        Err(error) => return stop(&done, error.to_string()),
    };
    if !repository.is_before(last, &fetched)? || !repository.is_before(develop, &fetched)? {
        return stop(
            &done,
            format!("the merge of #{number} does not follow {branch} here"),
        );
    }
    repository.move_branch(WORK, &fetched, Some(develop))?;
    Ok(Ok((fetched, Some(number))))
}

/// Closes the issue of the epic and deletes its branch. Says what came of it; the merge is made,
/// so nothing here is a refusal.
pub(crate) fn cleanup(
    repository: &Repository,
    epic: &Epic,
    forge: &dyn Forge,
    branch: &str,
    remote: Option<&str>,
    merge: &str,
    pull_request: Option<u64>,
) -> String {
    let mut report = String::new();
    let text = project_files::text(
        &repository.root,
        &format!("{}/epic.md", project_files::epic_folder(epic)),
    );
    let from_merge = repository.file_in(
        merge,
        &format!("{}/epic.md", project_files::epic_folder(epic)),
    );
    let text = from_merge
        .ok()
        .flatten()
        .or_else(|| text.ok().flatten())
        .unwrap_or_default();
    match epic_file::issue(&text) {
        Some(number) => {
            let comment = match pull_request {
                Some(number) => format!("Done in #{number}."),
                None => format!("Done in {merge:.7}."),
            };
            let reference = forge::reference(forge.name(), number);
            report += &match forge.close_issue(&repository.root, number, &comment) {
                Ok(()) => format!("Its issue {reference} is closed.\n"),
                Err(reason) => format!(
                    "Its issue {reference} could not be closed ({reason}). Close it yourself; \
                     `devflow sync push` does it too.\n"
                ),
            };
        }
        None => report += "Its issue is pending; `devflow sync push` opens and closes it.\n",
    }
    match repository.delete_branch(branch) {
        Ok(()) => report += &format!("The branch {branch} is deleted.\n"),
        Err(error) => report += &format!("The branch {branch} was kept ({error}).\n"),
    }
    if let Some(remote) = remote {
        match repository.remote_commit(remote, branch) {
            Ok(Some(commit)) => match repository.delete_remote_branch(remote, branch, &commit) {
                Ok(()) => report += &format!("The branch {branch} on {remote} is deleted.\n"),
                Err(error) => {
                    report += &format!("The branch {branch} on {remote} was kept ({error}).\n");
                }
            },
            Ok(None) => {}
            Err(error) => report += &format!("{remote} could not be asked ({error}).\n"),
        }
    }
    report
}
