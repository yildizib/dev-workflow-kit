//! Fetches what a release holds, with `curl`, and opens a package with `tar`.

use std::path::Path;
use std::process::Command;

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("`{program}` could not be run: {error}"))?;
    match output.status.success() {
        true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        false => Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()),
    }
}

/// The system and the processor of this machine, as `uname` names them.
pub fn platform() -> Result<(String, String), String> {
    let system = run("uname", &["-s"])?.trim().to_owned();
    let machine = run("uname", &["-m"])?.trim().to_owned();
    Ok((system, machine))
}

/// The address that `address` leads to after its redirects.
pub fn redirected_to(address: &str) -> Result<String, String> {
    run(
        "curl",
        &[
            "-fsSLI",
            "-o",
            "/dev/null",
            "-w",
            "%{url_effective}",
            address,
        ],
    )
}

/// Saves what `address` holds in `file`.
pub fn download(address: &str, file: &Path) -> Result<(), String> {
    let file = file.to_string_lossy();
    run("curl", &["-fsSL", address, "-o", &file]).map(drop)
}

/// Unpacks `archive` into the existing folder `folder`.
pub fn unpack(archive: &Path, folder: &Path) -> Result<(), String> {
    let (archive, folder) = (archive.to_string_lossy(), folder.to_string_lossy());
    run("tar", &["-xzf", &archive, "-C", &folder]).map(drop)
}
