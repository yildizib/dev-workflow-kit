//! Runs the commands of the configuration. Nothing else in devflow goes through a shell.

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use super::background;

#[derive(Debug)]
pub struct Finished {
    pub status: ExitStatus,
    /// Everything the command wrote, stdout and stderr in the order it was written.
    pub output: Vec<u8>,
}

/// What git tells its hooks about the commit that is being made. A command that uses git itself
/// must not see it: it would work on the wrong repository or index.
pub(super) const OF_A_HOOK: [&str; 7] = [
    "GIT_DIR",
    "GIT_COMMON_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// Runs `command` in `dir`, with `files` as its arguments (`"$@"`), and waits for its end. It gets no input, so it cannot wait for an answer.
pub fn run(dir: &Path, command: &str, files: &[OsString]) -> io::Result<Finished> {
    let (mut reader, writer) = io::pipe()?;
    let mut shell = Command::new("sh");
    shell
        .args(["-c", command, "sh"])
        .args(files)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer);
    for name in OF_A_HOOK {
        shell.env_remove(name);
    }
    // The mark of a background run belongs to the run, not to the commands it starts.
    shell.env_remove(background::EPIC_VERIFY_RUN);
    let mut child = shell.spawn()?;
    // It holds our writing ends of the pipe; the reader sees no end while they are open.
    drop(shell);
    let mut output = Vec::new();
    let read = reader.read_to_end(&mut output);
    let status = child.wait()?;
    read?;
    Ok(Finished { status, output })
}
