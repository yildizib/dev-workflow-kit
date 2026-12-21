//! The temporary paths that the configuration names, looked at with care before they are deleted.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Place {
    Missing,
    /// Relative to the root and spelled as on the disk, which can ignore upper and lower case.
    At(PathBuf),
    /// Must not be deleted; the text says why.
    Protected(&'static str),
}

/// Where the `path` of the configuration leads. A link is not followed at its end: only the link
/// itself is temporary.
pub fn place(root: &Path, path: &str) -> io::Result<Place> {
    let root = fs::canonicalize(root)?;
    // Without this, `link/` would mean what the link points to.
    let parts = Path::new(path).components();
    let path: PathBuf = parts
        .filter(|part| matches!(part, Component::Normal(_)))
        .collect();
    let full = root.join(&path);
    let kind = match fs::symlink_metadata(&full) {
        Ok(data) => data.file_type(),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Ok(Place::Missing);
        }
        Err(error) => return Err(error),
    };
    let real = match (kind.is_symlink(), full.parent(), full.file_name()) {
        (true, Some(folder), Some(name)) => fs::canonicalize(folder)?.join(name),
        _ => fs::canonicalize(&full)?,
    };
    let Ok(inside) = real.strip_prefix(&root) else {
        return Ok(Place::Protected("it leads out of the project"));
    };
    if inside.as_os_str().is_empty() {
        return Ok(Place::Protected("it is the project itself"));
    }
    if inside.starts_with(".git") {
        return Ok(Place::Protected("it belongs to git"));
    }
    Ok(Place::At(inside.to_owned()))
}

/// Deletes a file, a link or a folder with all that is in it. Links in it are not followed.
pub fn delete(root: &Path, path: &Path) -> io::Result<()> {
    let full = root.join(path);
    if fs::symlink_metadata(&full)?.is_dir() {
        fs::remove_dir_all(full)
    } else {
        fs::remove_file(full)
    }
}
