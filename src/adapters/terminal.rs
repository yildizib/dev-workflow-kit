//! Asks the developer something in the terminal in which devflow runs.

use std::io::{self, IsTerminal, Write};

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
