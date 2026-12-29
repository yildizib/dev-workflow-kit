//! The copies of a project in which devflow checks and builds (decision record 0011). They lie
//! in the devflow home, because a tool that looks for installed packages in the folders above
//! would find those of the working copy from any folder inside the project.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use super::{GitError, Repository, answer, command, succeed};
use crate::adapters::home::devflow_home;
use crate::core::release::parse_version;

/// The folder of all copies in the devflow home.
const COPIES: &str = "copies";
/// Where an older devflow kept its copies, and still the place of its records.
const RECORDS: &str = "devflow";
/// The copy of an older devflow that shares its folder with the proofs and the packages.
const SHARED: &str = "release";
/// Holds these proofs and packages while that copy is removed.
const KEPT: &str = "release-kept";

impl Repository {
    /// Brings a whole content into a working copy of its own, and gives its folder and
    /// whether it is new. The copy stays, so the next time only the changed files are written,
    /// and what the commands of the project left there is used again.
    pub fn copy_of(&self, content: &str) -> Result<(PathBuf, bool), GitError> {
        self.copy_in("staged", content)
    }

    /// The same in the copy `name`: each use has a copy of its own.
    pub fn copy_in(&self, name: &str, content: &str) -> Result<(PathBuf, bool), GitError> {
        let own = self.own_folder()?;
        self.remove_old_copies(&own.join(RECORDS))?;
        let folder = self.copies(&own)?.join(name);
        let is_new = !is_copy_of(&folder, &self.common_folder()?);
        if is_new {
            unless_missing(&folder, fs::remove_dir_all(&folder))?;
            let args = [
                // The hooks of the project have nothing to do with it.
                "-c",
                "core.hooksPath=/dev/null",
                "worktree",
                "add",
                "--quiet",
                "--force",
                "--detach",
                "--no-checkout",
            ];
            let mut command = command(&self.root, &args);
            command.arg(&folder).env_remove("GIT_INDEX_FILE");
            succeed(command, &["worktree", "add"])?;
        }
        let args = ["read-tree", "--reset", "-u", content];
        let mut command = command(&folder, &args);
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
            command.env_remove(name);
        }
        succeed(command, &args)?;
        Ok((folder, is_new))
    }

    /// The folder for the copies of this working copy. Two projects with the same name, and two
    /// worktrees of one project, have git folders of their own and so do not share it.
    fn copies(&self, own: &Path) -> Result<PathBuf, GitError> {
        let home = devflow_home().ok_or(GitError::NoHome)?;
        let folder = home.join(COPIES).join(place(&self.root, own));
        // The real path, because that is what git keeps.
        fs::create_dir_all(&folder)
            .and_then(|()| fs::canonicalize(&folder))
            .map_err(|error| GitError::Unwritable {
                path: folder,
                error,
            })
    }

    /// Removes the copies that an older devflow made in `records`, in the git folder. The proofs
    /// and the packages there stay.
    fn remove_old_copies(&self, records: &Path) -> Result<(), GitError> {
        let list = answer(&self.root, &["worktree", "list", "--porcelain", "-z"])?;
        let (shared, kept) = (records.join(SHARED), records.join(KEPT));
        for line in list.split(|byte| *byte == 0) {
            let Some(path) = line.strip_prefix(b"worktree ") else {
                continue;
            };
            let old = PathBuf::from(OsString::from_vec(path.to_vec()));
            if old.parent() != Some(records) {
                continue;
            }
            if old == shared {
                move_records(&shared, &kept)?;
            }
            let args = ["worktree", "remove", "--force"];
            let mut command = command(&self.root, &args);
            command.arg(&old).env_remove("GIT_INDEX_FILE");
            succeed(command, &args)?;
        }
        // Also what a run that was stopped left behind.
        if kept.exists() {
            move_records(&kept, &shared)?;
            unless_missing(&kept, fs::remove_dir(&kept))?;
        }
        Ok(())
    }
}

/// Moves the proofs (`<version>.md`) and the packages (`<version>/`) of the releases.
fn move_records(from: &Path, to: &Path) -> Result<(), GitError> {
    let moved = || -> io::Result<()> {
        if !from.exists() {
            return Ok(());
        }
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let name = entry.file_name();
            let text = name.to_string_lossy();
            if parse_version(text.strip_suffix(".md").unwrap_or(&text)).is_some() {
                fs::rename(entry.path(), to.join(&name))?;
            }
        }
        Ok(())
    };
    moved().map_err(|error| GitError::Unwritable {
        path: from.to_owned(),
        error,
    })
}

fn unless_missing(path: &Path, done: io::Result<()>) -> Result<(), GitError> {
    match done {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(GitError::Unwritable {
            path: path.to_owned(),
            error,
        }),
        _ => Ok(()),
    }
}

/// Whether git knows `folder` as a worktree of the repository with the git folder `common`. The
/// copy outlives a project that was deleted, and another one can lie at its path since then.
fn is_copy_of(folder: &Path, common: &Path) -> bool {
    let link = folder.join(".git");
    // Both files can hold a path that is relative to the folder they lie in.
    let named = |file: &Path, from: &Path, prefix: &str| -> Option<PathBuf> {
        let text = fs::read(file).ok()?;
        let path = text.strip_prefix(prefix.as_bytes())?.trim_ascii_end();
        let path = PathBuf::from(OsString::from_vec(path.to_vec()));
        fs::canonicalize(from.join(path)).ok()
    };
    let Some(entry) = named(&link, folder, "gitdir: ") else {
        return false;
    };
    let back = named(&entry.join("gitdir"), &entry, "");
    let real = |path: &Path| fs::canonicalize(path).ok();
    real(common).is_some_and(|common| entry.starts_with(common))
        && back.is_some()
        && back == real(&link)
}

/// The name of the project, to be read, and a number made of the path of its git folder.
fn place(root: &Path, own: &Path) -> String {
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let is_plain = |letter: &char| letter.is_ascii_alphanumeric() || "-_.".contains(*letter);
    let name: String = name
        .chars()
        .map(|letter| if is_plain(&letter) { letter } else { '-' })
        .take(40)
        .collect();
    format!("{name}-{:016x}", number(own.as_os_str().as_bytes()))
}

/// FNV-1a. The hash of the standard library may change with a version of Rust, and the copies
/// would be made again.
fn number(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e25_t04_c1_each_project_and_each_worktree_has_a_place_of_its_own() {
        let of = |root: &str, own: &str| place(Path::new(root), Path::new(own));
        let shop = of("/a/shop", "/a/shop/.git");
        assert!(shop.starts_with("shop-"), "{shop}");
        assert_eq!(shop, of("/a/shop", "/a/shop/.git"));
        assert_ne!(shop, of("/b/shop", "/b/shop/.git"));
        assert_ne!(shop, of("/a/shop", "/a/shop/.git/worktrees/shop"));
        // The commands of the project run in it, so the name holds nothing special.
        let odd = of("/a/my shop $1", "/a/my shop $1/.git");
        assert!(odd.starts_with("my-shop--1-"), "{odd}");
        // The number stays the same for every build of devflow.
        assert_eq!(number(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
