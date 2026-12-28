//! `devflow migrate kit`: renews the kit of a project that has devflow, on a branch of its own.

use std::fmt::Write;
use std::path::Path;

use super::existing::is_there;
use super::{InitError, hooks, put_copy, switch_off_hooks, take_back, with_left};
use crate::adapters::agents;
use crate::adapters::git::{self, Repository};
use crate::adapters::program::{Copy, VERSION};
use crate::adapters::written_files::WrittenFiles;
use crate::core::kit::{self, MIGRATE, WORK};
use crate::core::update::is_newer;

/// A file of the kit with the text that it gets.
struct Change {
    path: &'static str,
    text: String,
    /// Whether the file is there already.
    exists: bool,
}

fn refused(text: String) -> InitError {
    InitError::Refused(text)
}

pub fn kit(dir: &Path) -> Result<String, InitError> {
    let Some(repository) = Repository::find_any(dir)? else {
        return Err(refused(
            "this folder is not in a git repository.".to_owned(),
        ));
    };
    let remote = repository.remote()?;
    let work = is_there(&repository, WORK, remote.as_deref())?;
    let project = match &work {
        Some(work) => repository.file_in(work, kit::VERSION)?,
        None => None,
    };
    let (Some(work), Some(project)) = (work, project) else {
        return Err(refused(format!(
            "{WORK} of this project has no devflow ({}). `devflow init` sets a new project up, \
             and `devflow migrate all` takes in a project that is under way.",
            kit::VERSION
        )));
    };
    let project = project.trim().to_owned();
    if is_newer(&project, VERSION) {
        return Err(refused(format!(
            "this project runs devflow {project}, which is newer than this devflow {VERSION}. \
             Run `devflow update`, then `devflow migrate kit` again."
        )));
    }
    if !repository.is_clean()? {
        return Err(refused(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then run `devflow migrate kit` again."
                .to_owned(),
        ));
    }
    if is_there(&repository, MIGRATE, remote.as_deref())?.is_some() {
        return Err(refused(format!(
            "the branch {MIGRATE} exists already. Merge it into {WORK}, or delete it and run \
             `devflow migrate kit` again."
        )));
    }

    let (changes, own) = renewed(&repository, &work, &project)?;
    if changes.is_empty() {
        return Ok(format!(
            "The kit of this project is current (devflow {VERSION}). Nothing was changed.\n{}",
            left_as_they_are(&own)
        ));
    }
    git::can_commit(&repository.root)?;
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };

    // From here on something is written, and an error has to take it back.
    let mut made = Vec::new();
    let mut written = WrittenFiles::default();
    let copy = Copy::of(&repository)?;
    let had_copy = copy.exists();
    let result = write(&repository, &work, &changes, &mut made, &mut written).and_then(|()| {
        put_copy(&copy)?;
        switch_off_hooks(&repository)?;
        let paths: Vec<&str> = changes.iter().map(|change| change.path).collect();
        Ok(repository.commit(&paths, "Renew the kit")?)
    });
    match result {
        Ok(()) => report(&repository, remote.as_deref(), &project, &changes, &own),
        Err(error) => {
            let mut left = take_back(written, &copy, had_copy);
            if !made.is_empty() && repository.go_back(&before, &made).is_err() {
                left.extend(made.into_iter().map(Into::into));
            }
            Err(with_left(error, left))
        }
    }
}

/// The files of the kit of the project on `work` that are not as the newest devflow writes them,
/// with the text that they get. The project's own parts of them are kept. The second list names the
/// files of the host that the project changed, which stay as they are.
fn renewed(
    repository: &Repository,
    work: &str,
    project: &str,
) -> Result<(Vec<Change>, Vec<&'static str>), InitError> {
    let mut guides: Vec<&'static str> = Vec::new();
    let mut with_hooks = Vec::new();
    for adapter in agents::all() {
        if let Some(guide) = adapter.guide_file()
            && repository.holds(work, guide)?
            && !guides.contains(&guide)
        {
            guides.push(guide);
        }
        let text = repository.file_in(work, adapter.hooks_file())?;
        // A tool is in use when some of its hooks are in place.
        let in_use = text.as_deref().is_some_and(|text| {
            adapter
                .missing_hooks(Some(text))
                .is_ok_and(|gone| gone.len() < adapter.hook_events().len())
        });
        if in_use {
            with_hooks.push((adapter, text.unwrap_or_default()));
        }
    }

    let mut changes = Vec::new();
    let mut consider = |path: &'static str, old: Option<String>, text: String| {
        if old.as_deref() != Some(text.as_str()) {
            changes.push(Change {
                path,
                text,
                exists: old.is_some(),
            });
        }
    };
    for path in kit::files(&guides) {
        let old = repository.file_in(work, path)?;
        if path == kit::VERSION {
            let text = format!("{VERSION}\n");
            // The text as it was, with its line end, decides whether the file differs.
            let current = (project == VERSION).then(|| format!("{project}\n"));
            consider(path, current.or(old), text);
            continue;
        }
        let base = old.clone().unwrap_or_default();
        match kit::with_devflow(
            path,
            &base,
            &guides,
            &crate::adapters::agents::ignored_files(),
        ) {
            Some(Ok(text)) => consider(path, old, text),
            Some(Err(line)) => {
                return Err(refused(format!(
                    "{path}:{line}: this marker of devflow has no partner. Remove the line and \
                     run `devflow migrate kit` again. Nothing was changed."
                )));
            }
            None => {}
        }
    }
    for (adapter, old) in with_hooks {
        let path = adapter.hooks_file();
        let text = adapter.add_hooks(Some(&old)).map_err(|why| {
            refused(format!(
                "{path} is not understood ({why}), so the hooks of devflow are not renewed. \
                 Correct it by hand. Nothing was changed."
            ))
        })?;
        consider(path, Some(old), text);
    }
    // The files of the host that the project names. One that is as an older devflow wrote it is
    // renewed; any other one is the project's own.
    let config = repository.file_in(work, kit::CONFIG)?;
    let trackers = config
        .and_then(|text| crate::formats::config::read(kit::CONFIG, &text).ok())
        .map(|config| config.trackers)
        .unwrap_or_default();
    let mut own = Vec::new();
    for file in crate::adapters::forges::of(&trackers).host_files() {
        let there = repository.blob_in(work, file.path)?;
        let is_older = |id: &String| file.older.contains(&id.as_str());
        if there.as_ref().is_none_or(is_older) {
            changes.push(Change {
                path: file.path,
                text: file.text.to_owned(),
                exists: there.is_some(),
            });
        } else if repository.file_in(work, file.path)?.as_deref() != Some(file.text) {
            own.push(file.path);
        }
    }
    Ok((changes, own))
}

/// A line for each file of the host that is not what devflow writes.
fn left_as_they_are(own: &[&str]) -> String {
    own.iter()
        .map(|path| {
            format!(
                "Left as it is: {path}. The project changed it, so devflow does not renew it; \
                 compare it with the one that `devflow init` writes.\n"
            )
        })
        .collect()
}

/// Starts the branch and writes the files on it.
fn write(
    repository: &Repository,
    work: &str,
    changes: &[Change],
    made: &mut Vec<String>,
    written: &mut WrittenFiles,
) -> Result<(), InitError> {
    repository.start_branch(MIGRATE, work)?;
    made.push(MIGRATE.to_owned());
    for change in changes {
        let result = match change.exists {
            true => written.change(&repository.root, change.path, &change.text),
            false => written.write(&repository.root, change.path, &change.text),
        };
        result.map_err(|error| InitError::NotWritten {
            file: change.path.to_owned(),
            error,
        })?;
    }
    Ok(())
}

fn report(
    repository: &Repository,
    remote: Option<&str>,
    project: &str,
    changes: &[Change],
    own: &[&str],
) -> Result<String, InitError> {
    let mut out = format!(
        "The kit of {} is renewed, from devflow {project} to {VERSION}.\n\
         It is one commit on the branch {MIGRATE}, which starts from {WORK}. You are on it.\n",
        repository.root.display()
    );
    for change in changes {
        writeln!(out, "Renewed: {}", change.path)?;
    }
    out.push_str(&left_as_they_are(own));
    writeln!(
        out,
        "Git hooks: {}\n\nNext steps",
        hooks::switch_on(repository)?
    )?;
    match remote {
        Some(remote) => writeln!(
            out,
            "  Push the branch: git push --set-upstream {remote} {MIGRATE}\n\
             \x20 Open a pull request from {MIGRATE} into {WORK}, and merge it by squash"
        )?,
        None => writeln!(
            out,
            "  There is no remote for a pull request: merge {MIGRATE} into {WORK} here"
        )?,
    }
    writeln!(out, "  See what is still missing: devflow setup check")?;
    Ok(out)
}
