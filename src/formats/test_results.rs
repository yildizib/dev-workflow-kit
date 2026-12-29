//! What the tests of a project did: plain lines, the text output of `cargo test`, or a JUnit XML
//! report.
//!
//! A text that breaks off is refused. What it does not say must never look like a success.

mod cargo;
mod junit;
pub mod lines;

use super::terms::Mistake;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
    pub name: String,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed,
    /// The test is there but did not run.
    Skipped,
}

/// Reads the results of every test, in the order of the text.
pub fn read(text: &str) -> Result<Vec<TestResult>, Mistake> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim_start().starts_with('<') {
        junit::read(text)
    } else {
        cargo::read(text)
    }
}
