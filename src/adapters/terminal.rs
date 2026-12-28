//! Asks the developer something in the terminal in which devflow runs.

use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};

/// What a terminal sends for Ctrl-C when it is not told to stop the program.
const CTRL_C: u8 = 3;

/// Whether somebody can read a question and type an answer.
pub fn is_interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// The line that was typed. Without one, as at the end of the input, it is empty.
pub fn ask(question: &str) -> io::Result<String> {
    let mut out = io::stdout();
    write!(out, "{question}")?;
    out.flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_owned())
}

/// Asks for a decision of the developer. Only what is typed after the question answers it: what
/// was typed before, such as during a long QA, is dropped.
pub fn decide(question: &str) -> io::Result<String> {
    if io::stdin().is_terminal() {
        drop_typed_ahead()?;
    }
    ask(question)
}

/// Reads away what waits in the terminal. For that moment the terminal gives what it has at once,
/// also an unfinished line. Ctrl-C is only read in that moment and does not stop the program, so
/// the terminal always gets its old state back; the stop follows after that.
fn drop_typed_ahead() -> io::Result<()> {
    let before = stty(&["-g"])?;
    let dropped =
        stty(&["-isig", "-icanon", "min", "0", "time", "0"]).and_then(|_| what_is_waiting());
    stty(&[&before])?;
    if dropped?.contains(&CTRL_C) {
        return Err(io::Error::other("it was stopped with Ctrl-C"));
    }
    Ok(())
}

fn what_is_waiting() -> io::Result<Vec<u8>> {
    let mut waiting = Vec::new();
    let mut part = [0; 1024];
    let mut input = io::stdin().lock();
    loop {
        match input.read(&mut part)? {
            0 => return Ok(waiting),
            count => waiting.extend_from_slice(&part[..count]),
        }
    }
}

/// What `stty` says about the terminal of devflow, or does with it.
fn stty(args: &[&str]) -> io::Result<String> {
    let failed = |reason: &str| {
        io::Error::other(format!(
            "the terminal could not be prepared for a question: stty: {reason}"
        ))
    };
    let output = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
