//! Runs the real program.

use std::io;
use std::process::{Command, Output};

fn devflow(args: &[&str]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_devflow"))
        .args(args)
        .output()
}

#[test]
fn e01_t01_c1_version_is_printed() {
    let output = devflow(&["--version"]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("devflow {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn e01_t01_c2_unknown_command_names_the_help() {
    let output = devflow(&["nonsense"]).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("'nonsense'"), "{message}");
    assert!(message.contains("devflow help"), "{message}");
}
