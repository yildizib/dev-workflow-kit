//! Writes files that must not exist yet, and can take all of them back.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The files and folders that were made, in this order.
#[derive(Debug, Default)]
pub struct NewFiles {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl NewFiles {
    /// Writes `path` below `root` with its folders. A file that is there already is an error.
    pub fn write(&mut self, root: &Path, path: &str, text: &str, exec: bool) -> io::Result<()> {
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
            .mode(if exec { 0o777 } else { 0o666 })
            .open(&path)?;
        self.files.push(path);
        file.write_all(text.as_bytes())
    }

    /// Removes what was written. A folder that got other files in the meantime stays.
    /// Gives the files that could not be removed.
    pub fn undo(self) -> Vec<PathBuf> {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for folder in self.folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
        let left = |file: &PathBuf| file.symlink_metadata().is_ok();
        self.files.into_iter().filter(left).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_removes_only_what_was_written() {
        let root = std::env::temp_dir().join(format!("devflow-new-files-{}", std::process::id()));
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("mine"), "mine").unwrap();
        let mut new = NewFiles::default();
        new.write(&root, "docs/a/b/c", "text", false).unwrap();
        new.write(&root, "other/d", "text", true).unwrap();
        let error = new.write(&root, "mine", "text", false).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        fs::write(root.join("other/new"), "mine").unwrap();

        assert_eq!(new.undo(), Vec::<PathBuf>::new());
        assert_eq!(fs::read_to_string(root.join("mine")).unwrap(), "mine");
        assert_eq!(fs::read_dir(root.join("docs")).unwrap().count(), 0);
        assert_eq!(fs::read_dir(root.join("other")).unwrap().count(), 1);
        fs::remove_dir_all(&root).unwrap();
    }
}
