//! `devflow init`: sets devflow up in a project.

use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::adapters::git::{self, GitError, Repository};
use crate::adapters::new_files::NewFiles;
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{self, BRANCHES, CONFIG, HOOKS, WORK};

#[derive(Debug)]
pub enum InitError {
    Git(GitError),
    File(FileError),
    /// `dir` is a folder inside the repository `root`.
    NotAtRoot {
        root: PathBuf,
    },
    HasCommits,
    Exists(Vec<&'static str>),
    NotWritten {
        file: String,
        error: io::Error,
    },
    /// The first error, and what is still there because it could not be removed.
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
            Self::HasCommits => write!(
                f,
                "this repository has commits already. This version of devflow sets up \
                 new projects only."
            ),
            Self::Exists(files) => write!(
                f,
                "nothing was changed, because devflow would overwrite: {}. \
                 Move them away and run `devflow init` again.",
                files.join(", ")
            ),
            Self::NotWritten { file, error } => {
                write!(f, "{file} could not be written: {error}. Nothing was kept.")
            }
            Self::Left { error, left } => {
                write!(f, "{error} These could not be removed again:")?;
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
    if let Some(repository) = &found {
        if !is_same(dir, &repository.root) {
            let root = repository.root.clone();
            return Err(InitError::NotAtRoot { root });
        }
        if repository.has_commits()? {
            return Err(InitError::HasCommits);
        }
    }
    let files = kit::new_project();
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

    // From here on something is written, and an error has to take it back.
    let is_new = found.is_none();
    let mut written = NewFiles::default();
    match set_up(dir, found, &files, &mut written) {
        Ok(repository) => report(&repository),
        Err(error) => {
            let mut left = written.undo();
            let folder = dir.join(".git");
            if is_new && folder.exists() && fs::remove_dir_all(&folder).is_err() {
                left.push(folder);
            }
            if left.is_empty() {
                return Err(error);
            }
            let error = Box::new(error);
            Err(InitError::Left { error, left })
        }
    }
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
    written: &mut NewFiles,
) -> Result<Repository, InitError> {
    let repository = match found {
        Some(repository) => repository,
        None => Repository::create(dir)?,
    };
    for file in files {
        written
            .write(dir, file.path, &file.text, file.executable)
            .map_err(|error| InitError::NotWritten {
                file: file.path.to_owned(),
                error,
            })?;
    }
    let paths: Vec<_> = files.iter().map(|file| file.path).collect();
    repository.first_commit(&paths, "Set up devflow", &BRANCHES, WORK)?;
    Ok(repository)
}

fn report(repository: &Repository) -> Result<String, InitError> {
    let branches = BRANCHES.join(", ");
    let mut out = format!(
        "devflow {} is set up in {}\n\
         Branches: {branches}, all at the first commit. You are on {WORK}.\n\
         The commit holds only the files of devflow; files you had here are not in it.\n\
         The git hooks in {HOOKS} are not switched on: this version has no checks for them yet.\n\
         \nNext steps\n",
        env!("CARGO_PKG_VERSION"),
        repository.root.display()
    );
    let remotes = repository.remotes()?;
    let remote = remotes.iter().find(|name| *name == "origin");
    if let Some(remote) = remote.or(remotes.first()) {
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
