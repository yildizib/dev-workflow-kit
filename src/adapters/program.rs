//! The copy of the program that a project runs, in `.devflow/bin/` of its main working copy
//! (decision record 0002).

use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The version of the program that is running.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy {
    folder: PathBuf,
}

impl Copy {
    /// `root` is the top folder of the main working copy.
    pub fn of(root: &Path) -> Self {
        Self {
            folder: root.join(".devflow/bin"),
        }
    }

    pub fn path(&self) -> PathBuf {
        self.folder.join("devflow")
    }

    /// The version of the copy; `None` when there is no complete one.
    pub fn version(&self) -> io::Result<Option<String>> {
        if !self.path().is_file() {
            return Ok(None);
        }
        match fs::read_to_string(self.folder.join("version")) {
            Ok(text) => Ok(Some(text.trim().to_owned())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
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
        fs::create_dir_all(&self.folder)?;
        // Hides the folder on every branch, also on one without the `.gitignore` of devflow.
        self.write("gitignore-new", ".gitignore", |new| fs::write(new, "*\n"))?;
        let program = std::env::current_exe()?;
        self.write("devflow-new", "devflow", |new| {
            fs::copy(&program, new)?;
            fs::set_permissions(new, fs::Permissions::from_mode(0o755))
        })?;
        // The last one: without it the copy does not count as complete.
        self.write("version-new", "version", |new| fs::write(new, VERSION))
    }

    /// Takes a copy away that `put` made in a project without one.
    pub fn remove(&self) -> io::Result<()> {
        fs::remove_dir_all(&self.folder)
    }

    /// Goes on as the copy, with the same arguments. Returns only when that is not possible.
    pub fn run(&self, args: &[OsString]) -> io::Error {
        Command::new(self.path()).args(args).exec()
    }

    /// Renames a finished file, so that a copy that is running or starting is never half written.
    fn write(
        &self,
        temporary: &str,
        name: &str,
        write: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        // Two commands can put the copy back at the same time.
        let temporary = format!("{temporary}-{}", std::process::id());
        let temporary = self.folder.join(temporary);
        let result =
            write(&temporary).and_then(|()| fs::rename(&temporary, self.folder.join(name)));
        if result.is_err() {
            // The first error is the one to report.
            let _ = fs::remove_file(&temporary);
        }
        result
    }
}
