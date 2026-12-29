//! Writes new files and changes others, and can take all of it back.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The files and folders that were made, and the files that were changed, in this order.
#[derive(Debug, Default)]
pub struct WrittenFiles {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
    /// With what they held before.
    changed: Vec<(PathBuf, Vec<u8>)>,
}

impl WrittenFiles {
    /// Writes `path` below `root` with its folders. A file that is there already is an error.
    pub fn write(&mut self, root: &Path, path: &str, text: &str) -> io::Result<()> {
        let path = root.join(path);
        let missing: Vec<_> = path
            .ancestors()
            .skip(1)
            .take_while(|folder| !folder.exists())
            .collect();
        for folder in missing.into_iter().rev() {
            fs::create_dir(folder)?;
            self.folders.push(folder.to_owned());
        }
        // No temporary file and rename here: a rename could replace a file of the developer.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        self.files.push(path);
        file.write_all(text.as_bytes())
    }

    /// Gives the file `path` below `root` another text and keeps its rights.
    pub fn change(&mut self, root: &Path, path: &str, text: &str) -> io::Result<()> {
        let path = root.join(path);
        let before = fs::read(&path)?;
        replace(&path, text.as_bytes())?;
        self.changed.push((path, before));
        Ok(())
    }

    /// Removes what was written and brings back what was changed. A folder that got other
    /// files in the meantime stays. Gives the files for which this did not work.
    pub fn undo(self) -> Vec<PathBuf> {
        let mut left = Vec::new();
        for (path, before) in self.changed {
            if replace(&path, &before).is_err() {
                left.push(path);
            }
        }
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for folder in self.folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
        let is_left = |file: &PathBuf| file.symlink_metadata().is_ok();
        left.extend(self.files.into_iter().filter(is_left));
        left
    }
}

/// Writes a temporary file beside `path` and renames it, so that `path` is never half written.
fn replace(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    // The number of the process, so that what a killed devflow left here stops no later one.
    name.push(format!(".devflow-new-{}", std::process::id()));
    let temporary = path.with_file_name(name);
    // Only a process that is gone can have left a file with this number.
    let _ = fs::remove_file(&temporary);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = file
        .write_all(content)
        .and_then(|()| file.set_permissions(fs::metadata(path)?.permissions()))
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_takes_back_only_what_was_written() {
        let root = std::env::temp_dir().join(format!("devflow-new-files-{}", std::process::id()));
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("mine"), "mine").unwrap();
        fs::write(root.join("other-text"), "before").unwrap();
        let mut new = WrittenFiles::default();
        new.write(&root, "docs/a/b/c", "text").unwrap();
        new.write(&root, "other/d", "text").unwrap();
        let error = new.write(&root, "mine", "text").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        fs::write(root.join("other/new"), "mine").unwrap();
        // A devflow that was killed while it wrote had the same number.
        let left = format!("other-text.devflow-new-{}", std::process::id());
        fs::write(root.join(left), "half").unwrap();
        new.change(&root, "other-text", "after").unwrap();
        let text = || fs::read_to_string(root.join("other-text")).unwrap();
        assert_eq!(text(), "after");

        assert_eq!(new.undo(), Vec::<PathBuf>::new());
        assert_eq!(text(), "before");
        assert_eq!(fs::read_to_string(root.join("mine")).unwrap(), "mine");
        assert_eq!(fs::read_dir(root.join("docs")).unwrap().count(), 0);
        assert_eq!(fs::read_dir(root.join("other")).unwrap().count(), 1);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 4);
        fs::remove_dir_all(&root).unwrap();
    }
}
