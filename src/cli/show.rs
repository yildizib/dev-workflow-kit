//! How a check and its result are shown.

use std::io::{self, Write};

use crate::adapters::shell::Finished;

/// Shows the name before the result, so that a slow command can be seen running.
pub fn start(out: &mut dyn Write, name: &str) -> io::Result<()> {
    write!(out, "  {name:15}  ")?;
    out.flush()
}

/// One indented line for each row, with the columns aligned.
pub fn table<const N: usize>(rows: &[[String; N]]) -> String {
    let mut width = [0; N];
    for row in rows {
        for (width, cell) in width.iter_mut().zip(row) {
            *width = cell.chars().count().max(*width);
        }
    }
    let mut text = String::new();
    for row in rows {
        let cells = row.iter().zip(width);
        let line: String = cells
            .map(|(cell, width)| format!("  {cell:width$}"))
            .collect();
        text += line.trim_end();
        text.push('\n');
    }
    text
}

/// Shows a check with what it found. Gives whether there is no problem.
pub fn report(out: &mut dyn Write, name: &str, problems: &[String]) -> io::Result<bool> {
    start(out, name)?;
    let result = if problems.is_empty() {
        "passed"
    } else {
        "failed"
    };
    writeln!(out, "{result}")?;
    for problem in problems {
        writeln!(out, "    {problem}")?;
    }
    Ok(problems.is_empty())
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
