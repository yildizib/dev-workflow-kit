//! `devflow release finish`: the shipped release comes back into `develop` and its branch goes.

use std::io::Write;
use std::path::Path;

use super::verify::on_release;
use crate::adapters::git::Repository;
use crate::adapters::{forges, project_files};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::cli::epic::newest;
use crate::cli::task::run_prepared;
use crate::core::forge::State;
use crate::core::kit::WORK;
use crate::core::release;
use crate::formats::config::Stage;

/// Merges the release branch into `develop` by a pull request with a merge commit, after the
/// checks of a task ran on the result of that merge, and then deletes the branch. The tag stays.
pub fn finish(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let version = match on_release(&repository) {
        Ok(version) => version,
        Err(reason) => return Ok(Err(reason)),
    };
    let branch = release::branch(&version);
    let tag = release::tag(&version);
    if !repository.is_clean()? {
        return Ok(Err("there are changes that are not committed.".to_owned()));
    }
    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let shipped = match repository.commit_of(&format!("refs/tags/{tag}"))? {
        Some(tagged) => repository.is_before(&head, &tagged)?,
        None => false,
    };
    if !shipped {
        return Ok(Err(format!(
            "release {version} is not shipped: {tag} is not on a commit that holds {branch}. \
             `devflow release ship` comes first."
        )));
    }
    let config = project_files::config(root)?.unwrap_or_default();
    let remote = repository.remote()?;
    let (forge, connection) = forges::connect(&repository, &config)?;
    let (true, Some(remote)) = (connection.is_connected(), remote) else {
        let host = forges::pending_host(forge);
        return Ok(Err(format!(
            "the release goes back by a pull request on {host}: it needs a tracker that names it \
             ({}), a remote, and a connection to {host}. {connection}",
            forges::how_to_connect()
        )));
    };
    let develop = match newest(&repository, WORK)? {
        Ok(develop) => develop,
        Err(reason) => return Ok(Err(reason)),
    };
    let mut done: Vec<String> = Vec::new();
    let stop = |done: &[String], reason: String| {
        let seen = match done.is_empty() {
            true => format!("Nothing was done on {}.", forge.shown_name()),
            false => format!("Done: {}.", done.join(", ")),
        };
        Ok(Err(format!(
            "the release is not finished: {reason}. {seen} Correct it and run `devflow release \
             finish` again; what is done is not repeated."
        )))
    };
    let merged_here = repository.is_before(&head, &develop)?;
    let mut number = None;
    let mut merge = develop.clone();
    if !merged_here {
        let Some(tree) = repository.merged_tree(&develop, &head)? else {
            return Ok(Err(format!(
                "{branch} and {WORK} have a conflict. Nothing was changed. Resolve it by a fix \
                 epic (E13), then run this again."
            )));
        };
        let (folder, _) = repository.copy_in("release-finish", &tree)?;
        let Some(checked) = project_files::config(&folder)? else {
            return Ok(Err("the merged result has no configuration.".to_owned()));
        };
        writeln!(
            out,
            "The checks of a task run on the result of the merge in {}",
            folder.display()
        )?;
        let outcome = run_prepared(&folder, &checked, Stage::Task, &[], out)?;
        if !outcome.problems.is_empty() {
            return Ok(Err(format!(
                "the merge of {branch} into {WORK} does not pass its checks: {}. Nothing was \
                 changed on {}.",
                outcome.problems.join(", "),
                forge.shown_name()
            )));
        }
        if let Err(error) = repository.push_branch(&remote, &branch) {
            return stop(&done, error.to_string());
        }
        done.push(format!("{branch} is pushed"));
        let existing = match forge.find_pull_request(root, &branch, Some(WORK)) {
            Ok(found) => found.filter(|found| found.state != State::Closed),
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
                let title = format!("Release {version}: Back into {WORK}");
                let body = "The release is shipped; its branch comes back into develop.\n";
                match forge.create_pull_request(root, WORK, &branch, &title, body) {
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
        let already = matches!(&existing, Some(found) if found.state == State::Merged);
        if !already {
            let subject = format!("Release {version}: Merge the release into {WORK}");
            if let Err(reason) = forge.merge_pull_request(root, pr, &head, &subject, "") {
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
            return stop(&done, format!("the merge of #{pr} does not hold {branch}"));
        }
        number = Some(pr);
    }
    // Only now, after the merge, the branch goes.
    match repository.commit_of(&format!("refs/heads/{WORK}"))? {
        Some(before) if repository.is_before(&before, &merge)? => {
            repository.move_branch(WORK, &merge, Some(&before))?;
        }
        Some(_) => {}
        None => repository.move_branch(WORK, &merge, None)?,
    }
    repository.switch(WORK)?;
    let mut report = String::new();
    match repository.delete_branch(&branch) {
        Ok(()) => report += &format!("The branch {branch} is deleted.\n"),
        Err(error) => report += &format!("The branch {branch} was kept ({error}).\n"),
    }
    match repository.remote_commit(&remote, &branch) {
        Ok(Some(commit)) => match repository.delete_remote_branch(&remote, &branch, &commit) {
            Ok(()) => report += &format!("The branch {branch} on {remote} is deleted.\n"),
            Err(error) => {
                report += &format!("The branch {branch} on {remote} was kept ({error}).\n")
            }
        },
        Ok(None) => {}
        Err(error) => report += &format!("{remote} could not be asked ({error}).\n"),
    }
    let by = number.map_or_else(String::new, |pr| format!(" by #{pr}"));
    writeln!(
        out,
        "\nRelease {version} is finished: {branch} is merged into {WORK}{by}, {merge:.7}.\n{report}The tag {tag} stays."
    )?;
    Ok(Ok(Exit::Passed))
}
