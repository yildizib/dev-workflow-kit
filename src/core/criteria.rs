//! What the tests say about the criteria of a task.

use crate::formats::epic::Criterion as EpicCriterion;
use crate::formats::tasks::{Criterion, ProofKind, TaskId};
use crate::formats::terms::EpicId;
use crate::formats::test_results::{Outcome, TestResult};

/// The ID of a criterion, for example `E03-T02-C1`.
pub fn id(epic: EpicId, task: TaskId, number: u32) -> String {
    format!("{epic}-{task}-C{number}")
}

/// The ID with the mark of the criterion, as the proof names it.
pub fn label(epic: EpicId, task: TaskId, criterion: &Criterion) -> String {
    let id = id(epic, task, criterion.number);
    match criterion.proof {
        ProofKind::Task => id,
        ProofKind::Epic => format!("{id} [epic]"),
        ProofKind::Manual => format!("{id} [manual]"),
    }
}

/// The ID of a criterion of the epic itself, for example `E28-C1`.
pub fn epic_id(epic: EpicId, number: u32) -> String {
    format!("{epic}-C{number}")
}

/// The ID of a criterion of the epic with its mark, as the proof names it: `[manual]` for one
/// that only the developer answers, `[epic]` for the others.
pub fn epic_label(epic: EpicId, criterion: &EpicCriterion) -> String {
    let id = epic_id(epic, criterion.number);
    let mark = if criterion.manual { "manual" } else { "epic" };
    format!("{id} [{mark}]")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Result<'a> {
    /// Every test that carries the ID passed.
    Green(Vec<&'a str>),
    /// These failed.
    Red(Vec<&'a str>),
    /// None ran.
    Empty,
}

/// The result of the criterion `id`. A test that was skipped counts as not there.
pub fn result<'a>(id: &str, tests: &'a [TestResult]) -> Result<'a> {
    let names = |outcome| -> Vec<&'a str> {
        let tests = tests.iter().filter(|test| test.outcome == outcome);
        let mut names = Vec::new();
        for name in tests.map(|test| test.name.as_str()) {
            // The same test can run in more than one check.
            if carries(name, id) && !names.contains(&name) {
                names.push(name);
            }
        }
        names
    };
    let failed = names(Outcome::Failed);
    let passed = names(Outcome::Passed);
    match (failed.is_empty(), passed.is_empty()) {
        (false, _) => Result::Red(failed),
        (true, false) => Result::Green(passed),
        (true, true) => Result::Empty,
    }
}

/// Why the criterion `id` has no proof, and the line that would be one.
pub fn missing(id: &str, tests: &[TestResult]) -> String {
    let is_skipped = tests.iter().any(|test| carries(&test.name, id));
    let why = match is_skipped {
        true => "its test was skipped",
        false => "no test with this ID has a result",
    };
    let name = id.to_ascii_lowercase().replace('-', "_");
    format!(
        "{why}. The test command writes one line for each test: `passed {name}_<what it shows>`"
    )
}

/// Whether the name of a test has the ID in it, in any case and with `_` or `-` between its
/// parts. `C1` is not found in `C10`.
fn carries(name: &str, id: &str) -> bool {
    let plain = |text: &str| text.to_ascii_lowercase().replace('-', "_");
    let (name, id) = (plain(name), plain(id));
    name.match_indices(&id).any(|(at, _)| {
        let after = name[at + id.len()..].chars().next();
        !after.is_some_and(|char| char.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tests(tests: &[(&str, Outcome)]) -> Vec<TestResult> {
        let tests = tests.iter().map(|(name, outcome)| TestResult {
            name: (*name).to_owned(),
            outcome: *outcome,
        });
        tests.collect()
    }

    #[test]
    fn e05_t03_c1_a_criterion_is_green_red_or_empty() {
        use Outcome::{Failed, Passed, Skipped};
        let id = id("E03".parse().unwrap(), "T02".parse().unwrap(), 1);
        assert_eq!(id, "E03-T02-C1");
        let (a, b, other) = ("card::e03_t02_c1_a", "test_E03_T02_C1_b", "e03_t02_c10_x");
        let cases: [(&[(&str, Outcome)], Result); 7] = [
            (&[], Result::Empty),
            (&[(other, Passed), ("e03_t01_c1", Failed)], Result::Empty),
            (&[(a, Skipped), (other, Passed)], Result::Empty),
            (&[(a, Passed), (b, Passed)], Result::Green(vec![a, b])),
            (&[(a, Passed), (b, Skipped)], Result::Green(vec![a])),
            (&[(a, Passed), (b, Failed)], Result::Red(vec![b])),
            (
                &[("E03-T02-C1: a", Passed)],
                Result::Green(vec!["E03-T02-C1: a"]),
            ),
        ];
        for (given, expected) in cases {
            assert_eq!(result(&id, &tests(given)), expected, "{given:?}");
        }
    }
}
