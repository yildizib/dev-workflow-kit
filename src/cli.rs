//! The command line: finds the command, runs it and gives the exit code.

mod status;

use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "\
devflow: a workflow tool for solo developers who build with an AI agent

Usage: devflow <command>

Commands:
  help         Show this text
  status       Show the branch, the releases, the epics and the open tasks
  --version    Show the version
";

/// How a command ended, as the caller of the program sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Passed,
    /// Wrong use, or an error of devflow itself.
    Error,
}

impl From<Exit> for ExitCode {
    fn from(exit: Exit) -> Self {
        match exit {
            Exit::Passed => Self::SUCCESS,
            Exit::Error => Self::from(2),
        }
    }
}

/// Runs the command in `args` (without the program name).
pub fn run(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    // Output that cannot be written is an error: a result nobody saw is not a pass.
    dispatch(args, out, err).unwrap_or(Exit::Error)
}

fn dispatch(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
    let Some((command, rest)) = args.split_first() else {
        return wrong_use(err, "no command given");
    };
    let command = command.to_string_lossy();
    let known = matches!(
        command.as_ref(),
        "help" | "--help" | "-h" | "--version" | "-V" | "status"
    );
    if !known {
        return wrong_use(err, &format!("unknown command '{command}'"));
    }
    if let Some(extra) = rest.first() {
        let extra = extra.to_string_lossy();
        return wrong_use(
            err,
            &format!("'{command}' takes no argument, got '{extra}'"),
        );
    }
    let text = match command.as_ref() {
        "status" => match status::text(&std::env::current_dir()?) {
            Ok(text) => text,
            Err(error) => {
                writeln!(err, "devflow: {error}")?;
                return Ok(Exit::Error);
            }
        },
        "--version" | "-V" => format!("devflow {}\n", env!("CARGO_PKG_VERSION")),
        _ => HELP.to_owned(),
    };
    out.write_all(text.as_bytes())?;
    out.flush()?;
    Ok(Exit::Passed)
}

fn wrong_use(err: &mut dyn Write, message: &str) -> io::Result<Exit> {
    writeln!(
        err,
        "devflow: {message}. Run `devflow help` to see the commands."
    )?;
    Ok(Exit::Error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with(args: &[&str]) -> (Exit, String, String) {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run(&args, &mut out, &mut err);
        (
            exit,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn help_goes_to_stdout() {
        let (exit, out, err) = run_with(&["help"]);
        assert_eq!((exit, out.as_str(), err.as_str()), (Exit::Passed, HELP, ""));
    }

    #[test]
    fn no_command_is_wrong_use() {
        let (exit, out, err) = run_with(&[]);
        assert_eq!((exit, out.as_str()), (Exit::Error, ""));
        assert!(err.contains("no command given"), "{err}");
    }

    #[test]
    fn an_extra_argument_is_refused() {
        let (exit, out, err) = run_with(&["--version", "now"]);
        assert_eq!((exit, out.as_str()), (Exit::Error, ""));
        assert!(err.contains("'now'"), "{err}");
    }

    #[test]
    fn output_that_cannot_be_written_is_an_error() {
        let mut full: &mut [u8] = &mut [];
        let exit = run(&["help".into()], &mut full, &mut Vec::new());
        assert_eq!(exit, Exit::Error);
    }
}
