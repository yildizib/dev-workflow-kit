//! Runs the commands of the configuration. Nothing else in devflow goes through a shell.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

#[derive(Debug)]
pub struct Finished {
    pub status: ExitStatus,
    /// Everything the command wrote, stdout and stderr in the order it was written.
    pub output: Vec<u8>,
}

/// Runs `command` in `dir` and waits for its end. It gets no input, so it cannot wait for an answer.
pub fn run(dir: &Path, command: &str) -> io::Result<Finished> {
    let (mut reader, writer) = io::pipe()?;
    let mut shell = Command::new("sh");
    shell
        .args(["-c", command])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer);
    let mut child = shell.spawn()?;
    // It holds our writing ends of the pipe; the reader sees no end while they are open.
    drop(shell);
    let mut output = Vec::new();
    let read = reader.read_to_end(&mut output);
    let status = child.wait()?;
    read?;
    Ok(Finished { status, output })
}
