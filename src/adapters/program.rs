//! The copy of the program that a project runs, in `.devflow/bin/` of its main working copy
//! (decision record 0002).
//!
//! A repository can bring a file with the same name. So devflow notes the hash of the copy it
//! made in the git folder, where a clone or a pull brings nothing, and only that copy runs.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::adapters::git::{self, GitError, Repository};

/// The version of the program that is running.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy {
    folder: PathBuf,
    /// The folder of the note, in the git folder.
    notes: PathBuf,
}

impl Copy {
    pub fn of(repository: &Repository) -> Result<Self, GitError> {
        let root = repository.main_root()?;
        Ok(Self::at(&root, &repository.common_folder()?))
    }

    /// `root` is the top folder of the main working copy.
    pub fn at(root: &Path, git_folder: &Path) -> Self {
        Self {
            folder: root.join(".devflow/bin"),
            notes: git_folder.join("devflow"),
        }
    }

    fn note(&self) -> PathBuf {
        self.notes.join("program")
    }

    pub fn path(&self) -> PathBuf {
        self.folder.join("devflow")
    }

    /// The version of the copy; `None` when there is no complete one that devflow put there.
    pub fn version(&self) -> io::Result<Option<String>> {
        if !self.path().is_file() || !self.is_ours()? {
            return Ok(None);
        }
        match fs::read_to_string(self.folder.join("version")) {
            Ok(text) => Ok(Some(text.trim().to_owned())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn is_ours(&self) -> io::Result<bool> {
        match fs::read_to_string(self.note()) {
            Ok(noted) => Ok(noted.trim() == self.hash()?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn hash(&self) -> io::Result<String> {
        git::hash_of(&self.notes, &self.path()).map_err(io::Error::other)
    }

    /// Whether the copy is the program that is running.
    pub fn is_running(&self) -> io::Result<bool> {
        match self.path().canonicalize() {
            Ok(path) => Ok(path == std::env::current_exe()?.canonicalize()?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Whether anything of a copy is there.
    pub fn exists(&self) -> bool {
        self.folder.exists()
    }

    /// Makes the program that is running the copy.
    pub fn put(&self) -> io::Result<()> {
        for folder in self.folder.ancestors().take(2) {
            if folder.is_symlink() {
                let link = folder.display();
                let reason = format!("{link} is a link, and devflow writes nothing through it");
                return Err(io::Error::other(reason));
            }
        }
        fs::create_dir_all(&self.folder)?;
        fs::create_dir_all(&self.notes)?;
        // Hides the folder on every branch, also on one without the `.gitignore` of devflow.
        write(&self.folder.join(".gitignore"), |new| fs::write(new, "*\n"))?;
        let program = std::env::current_exe()?;
        write(&self.path(), |new| {
            fs::copy(&program, new)?;
            fs::set_permissions(new, fs::Permissions::from_mode(0o755))
        })?;
        write(&self.folder.join("version"), |new| fs::write(new, VERSION))?;
        // The last one: until then the copy does not count as ours.
        let hash = self.hash()?;
        write(&self.note(), |new| fs::write(new, format!("{hash}\n")))
    }

    /// Takes a copy away that `put` made in a project without one.
    pub fn remove(&self) -> io::Result<()> {
        fs::remove_dir_all(&self.folder)?;
        match fs::remove_dir_all(&self.notes) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Goes on as the copy, with the same arguments. Returns only when that is not possible.
    pub fn run(&self, args: &[OsString]) -> io::Error {
        Command::new(self.path()).args(args).exec()
    }
}

/// Renames a finished file, so that a copy that is running or starting is never half written.
pub(super) fn write(path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    // Two commands can put the copy back at the same time.
    let temporary = path.with_added_extension(format!("new-{}", std::process::id()));
    // Fails when something is there already, also a link that leads elsewhere.
    File::create_new(&temporary)?;
    let result = write(&temporary).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    result
}
