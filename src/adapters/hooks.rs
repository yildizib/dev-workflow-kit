//! The git hooks of devflow, in the git folder that all branches and worktrees share
//! (decision record 0008). A clone or a pull brings nothing there and changes nothing there.

use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::git::{GitError, Repository};
use super::program::write;
use crate::core::kit::{self, HOOK, HOOKS};

pub struct Hooks {
    /// The script that finds the program of the project and runs it.
    script: PathBuf,
    /// Where git looks when no setting says otherwise.
    own: PathBuf,
    /// Where git really looks.
    pub used: PathBuf,
}

impl Hooks {
    pub fn of(repository: &Repository) -> Result<Self, GitError> {
        let folder = repository.common_folder()?;
        Ok(Self {
            script: folder.join("devflow/hook"),
            own: folder.join("hooks"),
            used: repository.hooks()?,
        })
    }

    /// Whether the setting `core.hooksPath` names another folder.
    pub fn is_elsewhere(&self) -> bool {
        self.used != self.own
    }

    /// Writes what is missing. A hook that is there already belongs to the project and stays.
    pub fn switch_on(&self) -> io::Result<()> {
        if text(&self.script)?.as_deref() != Some(HOOK) || !is_executable(&self.script)? {
            put(&self.script, HOOK)?;
        }
        // A link can lead to files that git follows.
        if self.own.is_symlink() {
            return Ok(());
        }
        for name in HOOKS {
            let path = self.own.join(name);
            if !path.is_symlink() && !path.try_exists()? {
                put(&path, &kit::hook(name))?;
            }
        }
        Ok(())
    }

    /// Takes the hooks away that `switch_on` wrote and nobody has changed since.
    pub fn switch_off(&self) -> io::Result<()> {
        for name in HOOKS {
            let path = self.own.join(name);
            if text(&path)? == Some(kit::hook(name)) {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    /// The hooks through which git does not reach devflow.
    pub fn missing(&self) -> io::Result<Vec<&'static str>> {
        if !is_executable(&self.script)? {
            return Ok(HOOKS.into());
        }
        let mut missing = Vec::new();
        for name in HOOKS {
            let path = self.used.join(name);
            let calls = text(&path)?.is_some_and(|text| kit::calls_devflow(&text, name));
            if !calls || !is_executable(&path)? {
                missing.push(name);
            }
        }
        Ok(missing)
    }
}

fn put(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    write(path, |new| {
        fs::write(new, text)?;
        fs::set_permissions(new, fs::Permissions::from_mode(0o755))
    })
}

/// A hook of the project can be a program, so it need not be text.
fn text(path: &Path) -> io::Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// git skips a hook that is not executable.
fn is_executable(path: &Path) -> io::Result<bool> {
    match fs::metadata(path) {
        Ok(data) => Ok(data.is_file() && data.permissions().mode() & 0o111 != 0),
        Err(error) if is_missing(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// The setting can name something that is no folder, such as `/dev/null`.
fn is_missing(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::IsADirectory
    )
}
