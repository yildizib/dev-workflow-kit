//! The archive of compiled files and its checksum, made with `tar` and `shasum`.

use std::path::Path;
use std::process::Command;

/// Packs `files`, given from `folder`, into the archive at `archive`, and gives why it failed.
pub fn pack(folder: &Path, files: &[String], archive: &Path) -> Result<(), String> {
    let output = Command::new("tar")
        .arg("-czf")
        .arg(archive)
        .arg("-C")
        .arg(folder)
        .args(files)
        .output()
        .map_err(|error| format!("`tar` could not be run: {error}"))?;
    match output.status.success() {
        true => Ok(()),
        false => Err(format!(
            "`tar` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}

/// The SHA-256 checksum of a file, as 64 hexadecimal signs.
pub fn checksum(file: &Path) -> Result<String, String> {
    for (program, args) in [("shasum", &["-a", "256"][..]), ("sha256sum", &[][..])] {
        let Ok(output) = Command::new(program).args(args).arg(file).output() else {
            continue;
        };
        let text = String::from_utf8_lossy(&output.stdout);
        let sum = text.split_whitespace().next().unwrap_or_default();
        if output.status.success() && sum.len() == 64 {
            return Ok(sum.to_owned());
        }
    }
    Err("neither `shasum` nor `sha256sum` could make the checksum.".to_owned())
}
