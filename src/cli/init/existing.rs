//! `devflow init` in a repository that has commits: everything happens on a branch of its own.

use std::fmt::Write;
use std::fs;

use super::{InitError, Tools, hooks, put_copy, switch_off_hooks, take_back, with_left};
use crate::adapters::git::{self, Repository};
use crate::adapters::program::Copy;
use crate::adapters::project_files;
use crate::adapters::written_files::WrittenFiles;
use crate::core::kit::{self, BRANCHES, CONFIG, GUIDE, INSTALL, PAGES, PLAN, WORK};

/// A permanent branch that is missing, and where it starts.
struct Missing {
    branch: &'static str,
    /// `None` for an empty branch with a history of its own.
    start: Option<String>,
}

pub fn run(repository: &Repository, tools: &Tools) -> Result<String, InitError> {
    if !repository.is_clean()? {
        return Err(InitError::Changes);
    }
    let remote = repository.remote()?;
    let missing = missing_branches(repository, remote.as_deref())?;
    // What the install branch will start from: the working copy can be on another branch.
    let start = missing.iter().find(|missing| missing.branch == WORK);
    let start = start.and_then(|missing| missing.start.as_deref());
    let start = start.unwrap_or(WORK);

    if repository.holds(start, kit::VERSION)? || repository.holds(start, CONFIG)? {
        return Err(InitError::HasDevflow);
    }
    if repository.holds(start, PLAN)? {
        return Err(InitError::HasPlan);
    }
    if is_there(repository, INSTALL, remote.as_deref())?.is_some() {
        return Err(InitError::HasBranch);
    }
    let files = tools.files(&repository.root)?;
    let hook_paths = tools.hook_paths();
    let guides = tools.guides();
    let mut in_the_way = Vec::new();
    for file in &files {
        let path = repository.root.join(file.path);
        let is_link = path.is_symlink() && !is_link_to_guide(repository, file.path);
        if is_link || path.exists() && !repository.holds("HEAD", file.path)? {
            in_the_way.push(file.path);
        }
    }
    if !in_the_way.is_empty() {
        return Err(InitError::Exists(in_the_way));
    }
    git::can_commit(&repository.root)?;
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };

    // From here on something is written, and an error has to take it back.
    let mut made = Vec::new();
    let mut written = WrittenFiles::default();
    let copy = Copy::of(repository)?;
    let had_copy = copy.exists();
    let result = set_up(
        repository,
        &missing,
        (&files, &hook_paths, &guides),
        &mut made,
        &mut written,
    );
    let result = result.and_then(|changed| {
        put_copy(&copy)?;
        switch_off_hooks(repository)?;
        Ok(repository.commit(&changed, "Set up devflow")?)
    });
    match result {
        Ok(()) => report(repository, remote.as_deref(), &missing, tools),
        Err(error) => {
            let mut left = take_back(written, &copy, had_copy);
            if !made.is_empty() && repository.go_back(&before, &made).is_err() {
                left.extend(made.into_iter().map(Into::into));
            }
            Err(with_left(error, left))
        }
    }
}

/// A branch that exists on the remote starts there, as far as the last fetch knows. Otherwise
/// the one for pages is empty, and the others start from `main`; without it from `master`, and without that from the last commit.
fn missing_branches(
    repository: &Repository,
    remote: Option<&str>,
) -> Result<Vec<Missing>, InitError> {
    let mut found = Vec::new();
    let mut main = None;
    for name in ["main", "master"] {
        if main.is_none() {
            main = is_there(repository, name, remote)?;
        }
    }
    let main = main.unwrap_or_else(|| "HEAD".to_owned());
    for branch in BRANCHES {
        match is_there(repository, branch, remote)? {
            Some(start) if start == branch => {}
            Some(start) => found.push(Missing {
                branch,
                start: Some(start),
            }),
            None => {
                let start = (branch != PAGES).then(|| main.clone());
                found.push(Missing { branch, start });
            }
        }
    }
    Ok(found)
}

/// The name under which `branch` can be used: its own, or the one of the remote.
pub(super) fn is_there(
    repository: &Repository,
    branch: &str,
    remote: Option<&str>,
) -> Result<Option<String>, InitError> {
    if repository
        .commit_of(&format!("refs/heads/{branch}"))?
        .is_some()
    {
        return Ok(Some(branch.to_owned()));
    }
    if let Some(remote) = remote {
        let name = format!("{remote}/{branch}");
        let known = repository.commit_of(&format!("refs/remotes/{name}"))?;
        return Ok(known.map(|_| name));
    }
    Ok(None)
}

/// Such a `CLAUDE.md` needs no line that imports the guide: it is the guide.
fn is_link_to_guide(repository: &Repository, path: &str) -> bool {
    let real = |path| fs::canonicalize(repository.root.join(path)).ok();
    path != GUIDE && real(path).is_some() && real(path) == real(GUIDE)
}

/// Makes the branches and writes the files. Gives the files that belong into the commit.
fn set_up(
    repository: &Repository,
    missing: &[Missing],
    (files, hook_paths, guides): (&[kit::File], &[&str], &[&'static str]),
    made: &mut Vec<String>,
    written: &mut WrittenFiles,
) -> Result<Vec<&'static str>, InitError> {
    let root = &repository.root;
    for Missing { branch, start } in missing {
        match start {
            Some(start) => repository.add_branch(branch, start)?,
            None => repository.add_empty_branch(branch)?,
        }
        made.push((*branch).to_owned());
    }
    repository.start_branch(INSTALL, WORK)?;
    made.push(INSTALL.to_owned());

    let mut changed = Vec::new();
    for file in files {
        let not_written = |error| InitError::NotWritten {
            file: file.path.to_owned(),
            error,
        };
        let path = root.join(file.path);
        // On this branch a link can lead elsewhere than on the one before.
        if path.is_symlink() {
            if is_link_to_guide(repository, file.path) {
                continue;
            }
            return Err(InitError::Exists(vec![file.path]));
        }
        let Some(text) = project_files::text(root, file.path)? else {
            // `.gitkeep` is only for a folder that is not there.
            let keeps = file.path.strip_suffix(".gitkeep");
            if keeps.is_some_and(|folder| root.join(folder).is_dir()) {
                continue;
            }
            written
                .write(root, file.path, &file.text)
                .map_err(not_written)?;
            changed.push(file.path);
            continue;
        };
        // The text of a hooks file already holds what the file had.
        if hook_paths.contains(&file.path) {
            if file.text != text {
                written
                    .change(root, file.path, &file.text)
                    .map_err(not_written)?;
                changed.push(file.path);
            }
            continue;
        }
        match kit::with_devflow(
            file.path,
            &text,
            guides,
            &crate::adapters::agents::ignored_files(),
        ) {
            Some(Ok(new)) if new != text => {
                written.change(root, file.path, &new).map_err(not_written)?;
                changed.push(file.path);
            }
            Some(Err(line)) => {
                let file = file.path;
                return Err(InitError::Marker { file, line });
            }
            _ => {}
        }
    }
    Ok(changed)
}

fn report(
    repository: &Repository,
    remote: Option<&str>,
    missing: &[Missing],
    tools: &Tools,
) -> Result<String, InitError> {
    let mut out = format!(
        "devflow {} is set up in {}\n\
         It is one commit on the branch {INSTALL}, which starts from {WORK}. You are on it.\n",
        env!("CARGO_PKG_VERSION"),
        repository.root.display()
    );
    for Missing { branch, start } in missing {
        match start {
            Some(start) => writeln!(out, "New branch: {branch}, from {start}")?,
            None => writeln!(out, "New branch: {branch}, empty, for published pages only")?,
        }
    }
    for file in tools.host_files() {
        if repository.file_in("HEAD", file.path)?.as_deref() != Some(file.text) {
            writeln!(
                out,
                "Left as it is: {}. The project had this file already, and it is not the one \
                 that devflow writes.",
                file.path
            )?;
        }
    }
    writeln!(
        out,
        "{}Git hooks: {}\n\nNext steps",
        tools.host_line(),
        hooks::switch_on(repository)?
    )?;
    if let Some(remote) = remote {
        let on_remote = format!("{remote}/");
        let new: Vec<_> = missing
            .iter()
            .filter(|missing| missing.start != Some(on_remote.clone() + missing.branch))
            .map(|missing| missing.branch)
            .collect();
        if !new.is_empty() {
            writeln!(
                out,
                "  Push the new branches, once: git push --set-upstream {remote} {}",
                new.join(" ")
            )?;
        }
        writeln!(
            out,
            "  Push the install: git push --set-upstream {remote} {INSTALL}\n\
             \x20 Open a pull request from {INSTALL} into {WORK}, and merge it by squash"
        )?;
    } else {
        writeln!(
            out,
            "  There is no remote for a pull request: merge {INSTALL} into {WORK} here"
        )?;
    }
    write!(
        out,
        "  Fill in the check commands in {CONFIG}\n\
         \x20 See what is still missing: devflow setup check\n"
    )?;
    Ok(out)
}
