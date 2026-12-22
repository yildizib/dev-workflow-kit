//! `devflow init`: sets devflow up in a project.

mod existing;

use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::hooks;
use crate::adapters::agents;
use crate::adapters::git::{self, GitError, Repository};
use crate::adapters::hooks::Hooks;
use crate::adapters::program::Copy;
use crate::adapters::project_files::{self, FileError};
use crate::adapters::written_files::WrittenFiles;
use crate::core::kit::{self, BRANCHES, CONFIG, INSTALL, PAGES, PLAN, WORK};

#[derive(Debug)]
pub enum InitError {
    Git(GitError),
    File(FileError),
    /// `dir` is a folder inside the repository `root`.
    NotAtRoot {
        root: PathBuf,
    },
    /// The working copy has changes that are not committed.
    Changes,
    /// The files of devflow are there already.
    HasDevflow,
    HasPlan,
    /// The branch of an earlier install exists still.
    HasBranch,
    /// A file that git does not follow, or a link, is where devflow writes.
    Exists(Vec<&'static str>),
    /// A line with one of the two markers of devflow has no partner.
    Marker {
        file: &'static str,
        line: usize,
    },
    NotWritten {
        file: String,
        error: io::Error,
    },
    /// The first error, and what could not be brought back.
    Left {
        error: Box<InitError>,
        left: Vec<PathBuf>,
    },
    Text(fmt::Error),
}

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::NotAtRoot { root } => write!(
                f,
                "this folder belongs to the repository in {}. Run `devflow init` there; \
                 for a project of its own, use a folder outside that repository.",
                root.display()
            ),
            Self::Changes => write!(
                f,
                "there are changes that are not committed. Commit them or put them away \
                 with `git stash --include-untracked`, then run `devflow init` again."
            ),
            Self::HasDevflow => write!(
                f,
                "this project has devflow already. \
                 Run `devflow setup check` to see what is missing."
            ),
            Self::HasPlan => write!(
                f,
                "this project has a plan already ({PLAN}). \
                 Run `devflow migrate all`, which takes the plan over."
            ),
            Self::HasBranch => write!(
                f,
                "the branch {INSTALL} exists already. Merge it into {WORK}, or delete it \
                 and run `devflow init` again."
            ),
            Self::Exists(files) => write!(
                f,
                "nothing was changed, because these are links or not in git, and devflow \
                 writes there: {}. Move them away or commit them as files, \
                 then run `devflow init` again.",
                files.join(", ")
            ),
            Self::Marker { file, line } => write!(
                f,
                "{file}:{line}: this marker of devflow has no partner. Remove the line \
                 and run `devflow init` again. Nothing was kept."
            ),
            Self::NotWritten { file, error } => {
                write!(f, "{file} could not be written: {error}. Nothing was kept.")
            }
            Self::Left { error, left } => {
                write!(f, "{error} These could not be brought back:")?;
                left.iter()
                    .try_for_each(|path| write!(f, " {}", path.display()))
            }
            Self::Text(error) => error.fmt(f),
        }
    }
}

impl From<GitError> for InitError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for InitError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<fmt::Error> for InitError {
    fn from(error: fmt::Error) -> Self {
        Self::Text(error)
    }
}

/// Sets the project in `dir` up and gives the text that says what was done and what is next.
pub fn run(dir: &Path) -> Result<String, InitError> {
    let found = Repository::find_any(dir)?;
    if let Some(repository) = &found
        && !is_same(dir, &repository.root)
    {
        let root = repository.root.clone();
        return Err(InitError::NotAtRoot { root });
    }
    // Not `.devflow` itself: an install that was given up leaves the copy of the program there.
    if project_files::exists(dir, kit::VERSION)? || project_files::exists(dir, CONFIG)? {
        return Err(InitError::HasDevflow);
    }
    if project_files::exists(dir, PLAN)? {
        return Err(InitError::HasPlan);
    }
    match found {
        Some(repository) if repository.has_commits()? => existing::run(&repository),
        found => new(dir, found),
    }
}

/// Without a repository, or in one without commits.
fn new(dir: &Path, found: Option<Repository>) -> Result<String, InitError> {
    let files = kit::new_project(&agents::guide_files());
    let mut existing = Vec::new();
    for file in &files {
        if project_files::exists(dir, file.path)? {
            existing.push(file.path);
        }
    }
    if !existing.is_empty() {
        return Err(InitError::Exists(existing));
    }
    git::can_commit(dir)?;
    let copy = match &found {
        Some(repository) => Copy::of(repository)?,
        None => Copy::at(dir, &dir.join(".git")),
    };

    // From here on something is written, and an error has to take it back.
    let is_new = found.is_none();
    let mut written = WrittenFiles::default();
    let had_copy = copy.exists();
    match set_up(dir, found, &files, &copy, &mut written) {
        Ok(repository) => report(&repository),
        Err(error) => {
            let mut left = take_back(written, &copy, had_copy);
            let folder = dir.join(".git");
            if is_new && folder.exists() && fs::remove_dir_all(&folder).is_err() {
                left.push(folder);
            }
            Err(with_left(error, left))
        }
    }
}

/// Gives what could not be brought back.
fn take_back(written: WrittenFiles, copy: &Copy, had_copy: bool) -> Vec<PathBuf> {
    let is_left = !had_copy && copy.exists() && copy.remove().is_err();
    let mut left = written.undo();
    if is_left {
        left.push(copy.path());
    }
    left
}

/// The hooks of an earlier install that was given up would check the commit of this one.
fn switch_off_hooks(repository: &Repository) -> Result<(), InitError> {
    let hooks = Hooks::of(repository)?;
    hooks.switch_off().map_err(|error| InitError::NotWritten {
        file: hooks.used.display().to_string(),
        error,
    })
}

fn put_copy(copy: &Copy) -> Result<(), InitError> {
    copy.put().map_err(|error| InitError::NotWritten {
        file: copy.path().display().to_string(),
        error,
    })
}

fn with_left(error: InitError, left: Vec<PathBuf>) -> InitError {
    if left.is_empty() {
        return error;
    }
    let error = Box::new(error);
    InitError::Left { error, left }
}

fn is_same(dir: &Path, root: &Path) -> bool {
    match (dir.canonicalize(), root.canonicalize()) {
        (Ok(dir), Ok(root)) => dir == root,
        _ => dir == root,
    }
}

fn set_up(
    dir: &Path,
    found: Option<Repository>,
    files: &[kit::File],
    copy: &Copy,
    written: &mut WrittenFiles,
) -> Result<Repository, InitError> {
    let repository = match found {
        Some(repository) => repository,
        None => Repository::create(dir)?,
    };
    for file in files {
        written
            .write(dir, file.path, &file.text)
            .map_err(|error| InitError::NotWritten {
                file: file.path.to_owned(),
                error,
            })?;
    }
    put_copy(copy)?;
    switch_off_hooks(&repository)?;
    let paths: Vec<_> = files.iter().map(|file| file.path).collect();
    repository.first_commit(&paths, "Set up devflow", BRANCHES)?;
    Ok(repository)
}

fn report(repository: &Repository) -> Result<String, InitError> {
    let mut out = format!(
        "devflow {} is set up in {}\n\
         Branches: main and {WORK} at the first commit, and {PAGES}, empty, for published pages only. \
         You are on {WORK}.\n\
         The commit holds only the files of devflow; files you had here are not in it.\n\
         Git hooks: {}\n\
         \nNext steps\n",
        env!("CARGO_PKG_VERSION"),
        repository.root.display(),
        hooks::switch_on(repository)?
    );
    if let Some(remote) = repository.remote()? {
        writeln!(
            out,
            "  Push the branches, once: git push --set-upstream {remote} {}",
            BRANCHES.join(" ")
        )?;
    }
    write!(
        out,
        "  Fill in the check commands in {CONFIG}, as soon as there is code.\n\
         \x20 See what is still missing: devflow setup check\n"
    )?;
    Ok(out)
}
