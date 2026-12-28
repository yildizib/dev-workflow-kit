//! `devflow fix ship`: a verified hotfix goes into `main` with its tag and its release.

use std::io::Write;
use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{agent, project_files, terminal};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::cli::epic::{cleanup, proved_and_reviewed, ready};
use crate::cli::release::{
    Built, Next, Publication, Standing, ask_where_built, connection, full_qa, publish, standing,
};
use crate::cli::task::OnEpic;
use crate::core::forge::{PullRequest, State};
use crate::core::kit::{MAIN, PLAN};
use crate::core::release::{self, Part};
use crate::formats::epic as epic_file;
use crate::formats::plan::Fix;
use crate::formats::status_line::with_value;
use crate::formats::terms::Status;

/// Ships the hotfix that is checked out as `version`: its own full QA, a pull request into
/// `main` with a merge commit, the tag, the packages and the release.
pub fn ship(
    dir: &Path,
    version: Option<&str>,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let version = match (on.epic.fix, version) {
        (Some(Fix::Hotfix), Some(version)) => version,
        (Some(Fix::Hotfix), None) => {
            return Ok(Err(
                "a hotfix needs its version: `devflow fix ship <version>`.".to_owned(),
            ));
        }
        (Some(Fix::Release), None) => return ship_release_fix(&repository, &on, out),
        (Some(Fix::Release), Some(_)) => {
            return Ok(Err(
                "a release fix has no version of its own: it goes into its release, so run \
                 `devflow fix ship` without one."
                    .to_owned(),
            ));
        }
        (None, _) => {
            return Ok(Err(
                "this is not a fix epic: `devflow release ship` ships a release.".to_owned(),
            ));
        }
    };
    if !agent::developer_is_here() {
        return Ok(Err(
            "only the developer ships a hotfix. Ask them to run `devflow fix ship <version>` in \
             a terminal of their own."
                .to_owned(),
        ));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed, and a hotfix ships what is committed."
                .to_owned(),
        ));
    }
    // A ship that stopped after the tag was set goes on with the same version: the tag of it
    // is not the last tag that counts.
    let own_tag = release::tag(version);
    let tags: Vec<String> = repository
        .tags()?
        .into_iter()
        .filter(|tag| *tag != own_tag)
        .collect();
    match release::next_patch(&tags) {
        Some(next) if next == version => {}
        Some(next) => {
            return Ok(Err(format!(
                "a hotfix is the next patch version after the last tag: {next}, not {version}."
            )));
        }
        None => {
            return Ok(Err(
                "there is no tag yet, so there is nothing to fix.".to_owned()
            ));
        }
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&commit)?.to_string();
    if let Err(reason) = proved_and_reviewed(&repository, &on, &code, "devflow fix verify")? {
        return Ok(Err(reason));
    }
    let (config, remote, forge) = match connection(&repository)? {
        Ok(found) => found,
        Err(reason) => return Ok(Err(reason)),
    };
    let plan = project_files::plan(&repository.root)?;
    let Some(found) = plan.iter().find_map(|plan| release::find(plan, version)) else {
        return Ok(Err(format!(
            "the plan has no release {version}; `devflow fix start` adds it."
        )));
    };
    let part = epic_part(&repository, &on)?;
    let notes = release::notes(found, &[part]);
    let file = release::notes_file(version);
    if project_files::text(&repository.root, &file)?.as_deref() != Some(&notes) {
        project_files::put(&repository.root, &file, &notes)?;
        let message = format!("{}: Write the release notes of the hotfix", on.epic.id);
        repository.commit_as_devflow(&[&file], &message)?;
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    writeln!(out, "The full QA of the hotfix:")?;
    let next = Next {
        ship: format!("devflow fix ship {version}"),
        failed: format!(
            "correct the failures on this branch, then `devflow fix verify`, `devflow epic review` \
             and `devflow fix ship {version}` again."
        ),
    };
    match full_qa(&repository, version, &next, out)? {
        Ok(Exit::Passed) => {}
        // The QA could not start, for example because the version is not the one that is shipped.
        Err(reason) => return Ok(Err(reason)),
        Ok(_) => {
            return Ok(Err(
                "the full QA is not green. The failures are above; correct them and run \
                 `devflow fix ship` again."
                    .to_owned(),
            ));
        }
    }
    let code = repository.fingerprint(&commit)?.to_string();
    if standing(&repository, version, &code)? != Standing::Green {
        return Ok(Err("the full QA is not green for this code.".to_owned()));
    }
    let tag = release::tag(version);
    let branch = crate::core::epic::branch(&on.epic);
    let question = format!(
        "{notes}\nShip hotfix {version}? This merges {branch} into {MAIN}, sets the tag {tag} and \
         publishes the release. Type yes or no: "
    );
    if terminal::decide(&question)? != "yes" {
        return Ok(Err(format!(
            "hotfix {version} was not shipped: the answer was not yes."
        )));
    }
    let built = match config.package.is_some() {
        true => ask_where_built(forge)?,
        false => Built::Here,
    };
    if config.package.is_some() && built == Built::Here {
        writeln!(
            out,
            "The packages are tried first, before anything is pushed"
        )?;
        if let Err(reason) =
            crate::cli::release::preflight(&repository, version, &commit, &config, out)?
        {
            return Ok(Err(format!(
                "the hotfix is not shipped: {reason}. Nothing was done on {}, in the remote \
                 or in the tags.",
                forge.shown_name()
            )));
        }
    }
    let publication = Publication {
        version,
        branch: &branch,
        commit: &commit,
        notes: &notes,
        title: "Hotfix",
        merge_message: format!("{}: Merge the hotfix into {MAIN}", on.epic.id),
        again: "`devflow fix ship`",
        built,
        forge,
    };
    let (merge, files) = match publish(dir, out, &repository, &config, &remote, &publication)? {
        Ok(done) => done,
        Err(reason) => return Ok(Err(reason)),
    };
    writeln!(
        out,
        "\nHotfix {version} is shipped: {MAIN} is at {merge:.7}, the tag is {tag}, and the \
         release is published with {files} files.\n\nNext step: `devflow fix finish` takes {branch} \
         back into develop."
    )?;
    Ok(Ok(Exit::Passed))
}

/// Ships a release fix into its release branch: the epic is set to completed, its pull request
/// is merged into `release/<version>` with one squash commit, its issue is closed and its branch
/// goes. The full QA is not run here: `devflow release verify` runs it again on the release.
fn ship_release_fix(
    repository: &Repository,
    on: &OnEpic,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let root = &repository.root;
    if !agent::developer_is_here() {
        return Ok(Err(
            "only the developer ships a fix. Ask them to run `devflow fix ship` in a terminal of \
             their own."
                .to_owned(),
        ));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed, and a fix ships what is committed."
                .to_owned(),
        ));
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&commit)?.to_string();
    if let Err(reason) = proved_and_reviewed(repository, on, &code, "devflow fix verify")? {
        return Ok(Err(reason));
    }
    let plan = project_files::plan(root)?;
    let version = plan
        .iter()
        .flat_map(|plan| &plan.releases)
        .find(|release| release.epics.iter().any(|epic| epic.id == on.epic.id))
        .map(|release| release.version.clone());
    let Some(version) = version else {
        return Ok(Err(format!(
            "no release of the plan has the epic {}.",
            on.epic.id
        )));
    };
    let (_, remote, forge) = match connection(repository)? {
        Ok(found) => found,
        Err(reason) => return Ok(Err(reason)),
    };
    let target = release::branch(&version);
    let before = repository.remote_commit(&remote, &target)?;
    let Some(local) = repository.commit_of(&format!("refs/heads/{target}"))? else {
        return Ok(Err(format!("there is no branch {target} here.")));
    };
    if let Some(before) = &before
        && local != *before
        && !repository.is_before(&local, before)?
    {
        return Ok(Err(format!(
            "{target} here has commits that {remote} does not have. Push it first."
        )));
    }
    let branch = crate::core::epic::branch(&on.epic);
    // The full QA was red, so no ship of the release has pushed its branch yet.
    let push = match before {
        Some(_) => String::new(),
        None => format!("pushes {target}, which {remote} does not have yet, and "),
    };
    let question = format!(
        "Fix {id} {name} goes into the release {version}.\nThis {push}merges {branch} into {target} with \
         one squash commit. Type yes or no: ",
        id = on.epic.id,
        name = on.epic.name
    );
    if terminal::decide(&question)? != "yes" {
        return Ok(Err(
            "the fix was not shipped: the answer was not yes.".to_owned()
        ));
    }
    let stop = |done: &[String], reason: String| {
        let seen = match done.is_empty() {
            true => format!("Nothing was done on {}.", forge.shown_name()),
            false => format!("Done: {}.", done.join(", ")),
        };
        Ok(Err(format!(
            "the fix is not shipped: {reason}. {seen} Correct it and run `devflow fix ship` again; \
             what is done is not repeated."
        )))
    };
    // The notes of the release name the fix, in a commit that the squash brings along.
    let commit = add_to_notes(repository, on, &version, commit)?;
    let mut done: Vec<String> = Vec::new();
    if before.is_none() {
        if let Err(error) = repository.push_branch(&remote, &target) {
            return stop(&done, error.to_string());
        }
        done.push(format!("{target} is pushed"));
    }
    if let Err(error) = repository.push_branch(&remote, &branch) {
        return stop(&done, error.to_string());
    }
    done.push(format!("{branch} is pushed"));
    let existing = match forge.find_pull_request(root, &branch, Some(&target)) {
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
            let title = format!("{}: Fix {version}", on.epic.id);
            let body = "The fix was verified and reviewed, and the developer said yes.";
            match forge.create_pull_request(root, &target, &branch, &title, body) {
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
    let merged = match existing {
        Some(PullRequest {
            state: State::Merged,
            ..
        }) => Ok(()),
        _ => forge.squash_pull_request(
            root,
            number,
            &commit,
            &format!("{}: Fix the release {version}", on.epic.id),
            "",
        ),
    };
    if let Err(reason) = merged {
        return stop(
            &done,
            format!("pull request #{number} could not be merged ({reason})"),
        );
    }
    done.push(format!("pull request #{number} is merged"));
    let merge = match repository.fetch_branch(&remote, &target) {
        Ok(merge) => merge,
        Err(error) => return stop(&done, error.to_string()),
    };
    if repository.content(&merge)? != repository.content(&commit)? {
        return stop(
            &done,
            format!(
                "the content of {target} is not the content of {branch}, so {target} got \
                 something else in the meantime. The branch is kept"
            ),
        );
    }
    if repository.is_before(&local, &merge)? {
        repository.move_branch(&target, &merge, Some(&local))?;
    }
    repository.switch(&target)?;
    let completed = set_completed(repository, on, &target, &remote)?;
    let mut report = cleanup(
        repository,
        &on.epic,
        forge,
        &branch,
        Some(&remote),
        &merge,
        Some(number),
    );
    report += &completed;
    writeln!(
        out,
        "Fix {} is in the release {version}: {target} is at {merge:.7}.\n\n{report}\nNext step: \
         `devflow release verify` runs the full QA again on {target}.",
        on.epic.id
    )?;
    Ok(Ok(Exit::Passed))
}

/// Writes `completed` for the epic into the plan of the release branch, as a commit by devflow,
/// and pushes it. Says what came of it; the merge is made, so nothing here is a refusal.
fn set_completed(
    repository: &Repository,
    on: &OnEpic,
    target: &str,
    remote: &str,
) -> Result<String, DocumentError> {
    let root = &repository.root;
    let plan = project_files::plan(root)?;
    let epic = plan
        .iter()
        .flat_map(|plan| &plan.releases)
        .flat_map(|release| &release.epics)
        .find(|epic| epic.id == on.epic.id);
    let Some(epic) = epic else {
        return Ok(format!(
            "The epic {} is not in the plan of {target}.\n",
            on.epic.id
        ));
    };
    if epic.status == Status::Completed {
        return Ok(String::new());
    }
    let text = project_files::text(root, PLAN)?.unwrap_or_default();
    let Some(text) = with_value(&text, epic.line + 1, "status", "completed") else {
        return Ok("The status of the epic is not where the plan says it is.\n".to_owned());
    };
    project_files::change(root, PLAN, &text)?;
    let message = format!("{}: Set the epic to completed", on.epic.id);
    if let Err(error) = repository.commit_as_devflow(&[PLAN], &message) {
        return Ok(format!(
            "The epic could not be set to completed ({error}).\n"
        ));
    }
    Ok(match repository.push_branch(remote, target) {
        Ok(()) => format!("The epic is completed in {target}.\n"),
        Err(error) => format!("The epic is completed in {target}, but not pushed ({error}).\n"),
    })
}

/// What the fix epic brings to the notes of a release: its goal and its epic criteria.
fn epic_part(repository: &Repository, on: &OnEpic) -> Result<Part, DocumentError> {
    let about = project_files::text(
        &repository.root,
        &format!("{}/epic.md", project_files::epic_folder(&on.epic)),
    )?
    .unwrap_or_default();
    Ok(Part {
        title: format!("{} {}", on.epic.id, on.epic.name),
        goal: on.epic.goal.clone(),
        criteria: epic_file::criteria(&about)
            .into_iter()
            .map(|line| line.trim_start_matches("- ").to_owned())
            .collect(),
    })
}

/// Adds the release fix to the notes of its release, as one commit of devflow on the fix branch,
/// so the squash brings it into the release. Returns the commit of the branch afterwards. A
/// release without a notes file is left as it is.
fn add_to_notes(
    repository: &Repository,
    on: &OnEpic,
    version: &str,
    commit: String,
) -> Result<String, DocumentError> {
    let file = release::notes_file(version);
    let Some(notes) = project_files::text(&repository.root, &file)? else {
        return Ok(commit);
    };
    let new = release::with_part(&notes, &epic_part(repository, on)?);
    if new == notes {
        return Ok(commit);
    }
    project_files::put(&repository.root, &file, &new)?;
    let message = format!("{}: Add the fix to the release notes", on.epic.id);
    repository.commit_as_devflow(&[&file], &message)?;
    Ok(repository.commit_of("HEAD")?.unwrap_or(commit))
}
