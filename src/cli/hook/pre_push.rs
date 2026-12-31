use std::io::Write;
use std::path::Path;

use super::{HookError, checks, proof};
use crate::adapters::agents;
use crate::adapters::git::Repository;
use crate::cli::secrets;
use crate::core::checks::is_code;
use crate::core::commit::{self, Misplaced};
use crate::core::kit::WORK;
use crate::core::push::{self, Need, Update};

/// `pre-push`: gives the reasons why the branches must not be pushed. `pushed` is what git
/// writes to the hook, and `remote` the name of the remote, or its address when it has none.
pub fn pre_push(
    dir: &Path,
    remote: &str,
    pushed: &str,
    out: &mut dyn Write,
) -> Result<Vec<String>, HookError> {
    let repository = Repository::find(dir)?;
    let updates = push::read(pushed).map_err(HookError::Push)?;
    let mut reasons = Vec::new();
    let (mut to_check, mut documents) = (Vec::new(), Vec::new());
    for update in &updates {
        let need = push::need(update);
        let (Need::Scan | Need::Documents | Need::Checks, Some(commit)) = (&need, &update.commit)
        else {
            if let Need::Refused(reason) = need {
                reasons.push(reason.to_string());
            }
            continue;
        };
        let known = known(&repository, update)?;
        let new = repository.new_blobs(commit, Some(remote), known)?;
        // A released false alarm cannot get into a commit that has its tag already.
        let list = if update.is_branch() { commit } else { "HEAD" };
        let found = secrets::committed(&repository, list, &new)?;
        // A tag and its branch can be pushed together.
        reasons.extend(found.filter(|found| !reasons.contains(found)));
        if need == Need::Checks && !is_checked(&repository, commit, known)? {
            match proof::of_a_push(&repository, &update.name, commit)? {
                Some(task) => writeln!(
                    out,
                    "devflow: the proof of {task} is green for this code, so the checks do not \
                     run again."
                )?,
                None => to_check.push(commit),
            }
        }
        if need == Need::Documents {
            documents.push(commit);
            reasons.extend(code_on_documents(&repository, &update.name, commit)?);
        }
    }
    to_check.dedup();
    documents.dedup();
    // What is refused anyway needs no slow check.
    if reasons.is_empty() {
        for commit in documents {
            reasons.extend(checks::of_documents(&repository, commit, out)?);
        }
        for commit in to_check {
            reasons.extend(checks::of_a_push(&repository, commit, out)?);
        }
    }
    Ok(reasons)
}

/// The reason, when a documents branch holds files that are not documents against `develop`.
fn code_on_documents(
    repository: &Repository,
    name: &str,
    commit: &str,
) -> Result<Option<String>, HookError> {
    let Some(base) = repository.common_commit(commit, WORK)? else {
        return Ok(None);
    };
    let changed = repository.changed(&base, commit)?;
    let files = commit::not_documents(&changed, super::is_config_open(repository)?);
    let branch = name.strip_prefix("refs/heads/").unwrap_or(name).to_owned();
    Ok((!files.is_empty()).then(|| Misplaced::Code { branch, files }.to_string()))
}

/// The commit the remote has now, when it is here too.
fn known<'a>(repository: &Repository, update: &'a Update) -> Result<Option<&'a str>, HookError> {
    Ok(match update.before.as_deref() {
        Some(before) if repository.has(before)? => Some(before),
        _ => None,
    })
}

/// Whether the branch has the same code on the remote already: only documents changed.
fn is_checked(
    repository: &Repository,
    commit: &str,
    known: Option<&str>,
) -> Result<bool, HookError> {
    let Some(known) = known else {
        return Ok(false);
    };
    let changed = repository.changed(known, commit)?;
    let guides = agents::guide_files();
    Ok(!changed.iter().any(|file| is_code(file, &guides)))
}
