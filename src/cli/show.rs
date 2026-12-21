//! How a check and its result are shown.

use std::io::{self, Write};

use crate::adapters::shell::Finished;

/// Shows the name before the result, so that a slow command can be seen running.
pub fn start(out: &mut dyn Write, name: &str) -> io::Result<()> {
    write!(out, "  {name:15}  ")?;
    out.flush()
}

/// Shows how `command` ended, with its output when it failed. Gives whether it passed.
pub fn result(out: &mut dyn Write, command: &str, finished: &Finished) -> io::Result<bool> {
    if finished.status.success() {
        writeln!(out, "passed")?;
        return Ok(true);
    }
    writeln!(out, "failed ({}): {command}", finished.status)?;
    for line in finished.output.split_inclusive(|byte| *byte == b'\n') {
        out.write_all(b"    ")?;
        out.write_all(line)?;
    }
    if !finished.output.is_empty() && !finished.output.ends_with(b"\n") {
        writeln!(out)?;
    }
    Ok(false)
}
