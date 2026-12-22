//! `devflow task clean`: removes what the finished tasks of the open epic left.

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::OnEpic;
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::adapters::temporary::{self, Place};
use crate::cli::documents::{Answer, DocumentError};
use crate::core::tasks as rules;

/// Something that `clean` deletes. Branches stand with the commit that was looked at.
pub enum Item {
    Remote {
        remote: String,
        branch: String,
        commit: String,
    },
    Local {
        branch: String,
    },
    Path(PathBuf),
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Remote { remote, branch, .. } => write!(f, "branch {branch} on {remote}"),
            Self::Local { branch } => write!(f, "branch {branch}"),
            Self::Path(path) => write!(f, "{}", path.display()),
        }
    }
}

/// The cleanup list.
#[derive(Default)]
pub struct Leftovers {
    pub items: Vec<Item>,
    /// What stays, and why.
    pub kept: Vec<String>,
}

pub fn clean(dir: &Path, out: &mut dyn Write) -> Answer {
    let repository = Repository::find(dir)?;
    let Some(branch) = OnEpic::open(&repository)? else {
        return Ok(Ok("No epic is open, so no task left anything.\n".to_owned()));
    };
    let on = match OnEpic::find(&repository, &branch)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let Leftovers { items, mut kept } = leftovers(&repository, &on)?;
    let checked_out = items.iter().any(
        |item| matches!(item, Item::Local { branch } if repository.branch.as_ref() == Some(branch)),
    );
    if checked_out {
        return Ok(Err(format!(
            "the branch of a finished task is checked out. Leave it with `git switch {branch}`, \
             then run `devflow task clean` again."
        )));
    }
    if !items.is_empty() {
        writeln!(out, "To delete:")?;
        for item in &items {
            writeln!(out, "  {item}")?;
        }
        writeln!(out)?;
        out.flush()?;
    }
    let mut deleted = 0;
    for item in &items {
        match delete(&repository, item)? {
            Ok(()) => deleted += 1,
            Err(reason) => kept.push(format!("{item}: {reason}")),
        }
    }
    let mut text = match deleted {
        0 => "Nothing was deleted.\n".to_owned(),
        _ => format!("Deleted: {deleted} of {}.\n", items.len()),
    };
    if !kept.is_empty() {
        text += "\nKept:\n";
        text.extend(kept.iter().map(|kept| format!("  {kept}\n")));
    }
    Ok(Ok(text + "\nNext step: `devflow task next` names it.\n"))
}

/// What the finished tasks of the epic left. Only a branch with exactly the name that
/// `task start` gives counts as theirs.
pub fn leftovers(repository: &Repository, on: &OnEpic) -> Result<Leftovers, DocumentError> {
    let mut found = Leftovers::default();
    let mut finished = on.tasks.iter().filter(|task| rules::is_closed(task.status));
    let remote = repository.remote()?;
    let is_merged = |commit: &str| repository.is_merged(commit, &on.branch, &on.base);
    for task in finished.clone() {
        let branch = rules::branch(on.epic.id, task);
        let here = repository.commit_of(&format!("refs/heads/{branch}"))?;
        let is_here_merged = match &here {
            Some(commit) => is_merged(commit)?,
            None => false,
        };
        let not_merged = "it has commits that are not merged. Look at them; when nobody needs \
                          them, delete the branch yourself";
        if let Some(remote) = &remote
            && let Some(commit) =
                repository.commit_of(&format!("refs/remotes/{remote}/{branch}"))?
        {
            // What was pushed can be an earlier state of what was merged.
            let is_earlier = match &here {
                Some(here) if is_here_merged => repository.is_before(&commit, here)?,
                _ => false,
            };
            let is_done = is_earlier || is_merged(&commit)?;
            let item = Item::Remote {
                remote: remote.clone(),
                branch: branch.clone(),
                commit,
            };
            match is_done {
                true => found.items.push(item),
                false => found.kept.push(format!("{item}: {not_merged}")),
            }
        }
        if here.is_some() {
            let item = Item::Local { branch };
            match is_here_merged {
                true => found.items.push(item),
                false => found.kept.push(format!("{item}: {not_merged}")),
            }
        }
    }
    // The task that is open now can need its temporary files.
    let branches = repository.branches("feature/")?;
    let is_open = rules::open_branch(on.epic.id, &on.tasks, &branches).is_some();
    if finished.next().is_some() && !is_open {
        temporary_paths(repository, &mut found)?;
    }
    Ok(found)
}

fn temporary_paths(repository: &Repository, found: &mut Leftovers) -> Result<(), DocumentError> {
    let root = &repository.root;
    let config = project_files::config(root)?.unwrap_or_default();
    for name in &config.temporary {
        let place = temporary::place(root, name).map_err(|error| FileError::Unreadable {
            file: name.clone(),
            error,
        })?;
        match place {
            Place::Missing => {}
            Place::Protected(why) => found.kept.push(format!("{name}: {why}")),
            Place::At(path) if repository.is_tracked(&path)? => {
                found.kept.push(format!("{name}: files in it are in git"));
            }
            Place::At(path) => found.items.push(Item::Path(path)),
        }
    }
    Ok(())
}

/// The inner error says why something was kept after all.
fn delete(repository: &Repository, item: &Item) -> Result<Result<(), String>, DocumentError> {
    match item {
        Item::Remote {
            remote,
            branch,
            commit,
        } => match repository.remote_commit(remote, branch)? {
            None => repository.forget_remote_branch(remote, branch)?,
            Some(now) if now == *commit => {
                repository.delete_remote_branch(remote, branch, commit)?;
            }
            Some(_) => {
                return Ok(Err(format!(
                    "it changed on {remote}. Run `git fetch {remote}`, then `devflow task clean` \
                     again"
                )));
            }
        },
        Item::Local { branch } => repository.delete_branch(branch)?,
        Item::Path(path) => {
            // An outer path of the list can have taken it along.
            if repository.root.join(path).symlink_metadata().is_ok() {
                let deleted = temporary::delete(&repository.root, path);
                deleted.map_err(|error| FileError::NotDeleted {
                    file: path.display().to_string(),
                    error,
                })?;
            }
        }
    }
    Ok(Ok(()))
}
