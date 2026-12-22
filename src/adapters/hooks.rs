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

    /// Whether the folder of the hooks is a link, through which nothing is written.
    pub fn is_linked(&self) -> bool {
        self.own.is_symlink()
    }

    /// The hooks through which git does not reach devflow, and why.
    pub fn gaps(&self) -> io::Result<Vec<(&'static str, Gap)>> {
        let script_is_there = is_executable(&self.script)?;
        let mut gaps = Vec::new();
        for name in HOOKS {
            let path = self.used.join(name);
            let gap = match text(&path)? {
                // A link that leads nowhere, or a folder, is not ours to replace.
                None if path.is_symlink() || path.exists() => Some(Gap::Own),
                None => Some(Gap::Absent),
                Some(text) if !kit::calls_devflow(&text, name) => Some(Gap::Own),
                Some(_) if !is_executable(&path)? => Some(Gap::NotExecutable),
                Some(_) if !script_is_there => Some(Gap::Absent),
                Some(_) => None,
            };
            gaps.extend(gap.map(|gap| (name, gap)));
        }
        Ok(gaps)
    }
}

/// Why git does not reach devflow through a hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gap {
    /// Devflow has not written it yet, or its script is missing.
    Absent,
    /// The project has a hook of its own, or a link, that does not call devflow.
    Own,
    /// It calls devflow, but git skips a hook that is not executable.
    NotExecutable,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of hooks of its own, with the script of devflow in it.
    fn hooks_in(name: &str) -> Hooks {
        let folder =
            std::env::temp_dir().join(format!("devflow-hooks-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let hooks = Hooks {
            script: folder.join("devflow/hook"),
            own: folder.join("hooks"),
            used: folder.join("hooks"),
        };
        fs::create_dir_all(&hooks.used).unwrap();
        put(&hooks.script, HOOK).unwrap();
        hooks
    }

    #[test]
    fn e05_t12_c1_the_reasons_for_a_gap_are_told_apart() {
        let hooks = hooks_in("gaps");
        let all = |gap| HOOKS.map(|name| (name, gap)).to_vec();
        assert_eq!(hooks.gaps().unwrap(), all(Gap::Absent));

        hooks.switch_on().unwrap();
        assert_eq!(hooks.gaps().unwrap(), []);

        // One of the project's own, one that git skips, and one that is a folder.
        put(&hooks.used.join("pre-commit"), "#!/bin/sh\nexit 0\n").unwrap();
        let loose = hooks.used.join("commit-msg");
        fs::set_permissions(&loose, fs::Permissions::from_mode(0o644)).unwrap();
        fs::remove_file(hooks.used.join("pre-push")).unwrap();
        fs::create_dir(hooks.used.join("pre-push")).unwrap();
        let expected = [
            ("pre-commit", Gap::Own),
            ("commit-msg", Gap::NotExecutable),
            ("pre-push", Gap::Own),
        ];
        assert_eq!(hooks.gaps().unwrap(), expected);

        // Without its script, a hook that calls it reaches nothing.
        fs::remove_file(&hooks.script).unwrap();
        assert_eq!(hooks.gaps().unwrap()[1], ("commit-msg", Gap::NotExecutable));
        fs::set_permissions(&loose, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(hooks.gaps().unwrap()[1], ("commit-msg", Gap::Absent));
        let _ = fs::remove_dir_all(hooks.own.parent().unwrap());
    }
}
