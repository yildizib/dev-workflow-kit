//! The text output of `cargo test`: one run for each test program.

use super::{Outcome, TestResult};
use crate::formats::terms::Mistake;

/// A run that has begun and has not said how it ended.
struct Run {
    line: usize,
    /// How many tests it announced.
    announced: usize,
    /// Its first result in the list.
    first: usize,
    /// From here on it shows what the tests printed, which can look like anything.
    shows_output: bool,
}

pub fn read(text: &str) -> Result<Vec<TestResult>, Mistake> {
    let mut results: Vec<TestResult> = Vec::new();
    let mut open: Option<Run> = None;
    let mut has_run = false;
    for (number, line) in (1..).zip(text.lines()) {
        let Some(run) = &mut open else {
            if let Some(announced) = announced(line) {
                has_run = true;
                open = Some(Run {
                    line: number,
                    announced,
                    first: results.len(),
                    shows_output: false,
                });
            }
            continue;
        };
        if let Some(counts) = counts(line) {
            let read = &results[run.first..];
            if read.len() == run.announced && counts == count(read) {
                open = None;
                continue;
            }
        }
        if run.shows_output {
            continue;
        }
        if announced(line).is_some() {
            return Err(unfinished(run));
        }
        run.shows_output = line == "failures:" || line == "successes:";
        results.extend(result(line));
    }
    if let Some(run) = open {
        return Err(unfinished(&run));
    }
    if !has_run {
        let message = "no test results; expected the output of `cargo test` or a JUnit XML report";
        return Err((1, message.to_owned()));
    }
    Ok(results)
}

fn unfinished(run: &Run) -> Mistake {
    let message = "this test run has no end that fits its tests; it broke off, or it ran with \
                   `--quiet` or `--nocapture`";
    (run.line, message.to_owned())
}

/// Reads `running 3 tests`.
fn announced(line: &str) -> Option<usize> {
    let (count, word) = line.strip_prefix("running ")?.split_once(' ')?;
    ["test", "tests"].contains(&word).then_some(())?;
    count.parse().ok()
}

/// Reads `test core::plan::tests::a_name ... ok`.
fn result(line: &str) -> Option<TestResult> {
    let (name, outcome) = line.strip_prefix("test ")?.split_once(" ... ")?;
    let outcome = match outcome.split([' ', ',']).next()? {
        "ok" => Outcome::Passed,
        "FAILED" => Outcome::Failed,
        "ignored" => Outcome::Skipped,
        _ => return None,
    };
    let name = name.strip_suffix(" - should panic").unwrap_or(name);
    Some(TestResult {
        name: name.to_owned(),
        outcome,
    })
}

const OUTCOMES: [(Outcome, &str); 3] = [
    (Outcome::Passed, "passed"),
    (Outcome::Failed, "failed"),
    (Outcome::Skipped, "ignored"),
];

/// Reads `test result: ok. 3 passed; 0 failed; 1 ignored; ...`, in the order of `OUTCOMES`.
fn counts(line: &str) -> Option<[usize; 3]> {
    let (_, counts) = line.strip_prefix("test result: ")?.split_once(". ")?;
    let mut parts = counts.split("; ");
    let mut read = [0; 3];
    for (count, (_, word)) in read.iter_mut().zip(OUTCOMES) {
        let part = parts.next()?.strip_suffix(word)?;
        *count = part.trim_end().parse().ok()?;
    }
    Some(read)
}

fn count(results: &[TestResult]) -> [usize; 3] {
    OUTCOMES.map(|(outcome, _)| results.iter().filter(|r| r.outcome == outcome).count())
}

#[cfg(test)]
mod tests {
    use super::super::read;
    use super::*;

    const OUTPUT: &str = "\
   Compiling payment v0.1.0 (/work)
     Running unittests src/lib.rs (target/debug/deps/payment-1)

running 3 tests
test card::e03_t02_c1_refuses ... FAILED
test card::later ... ignored, needs a printer ... or two
test card::slow has been running for over 60 seconds
test card::zero - should panic ... ok

failures:

---- card::e03_t02_c1_refuses stdout ----
running 1 test
test card::e03_t02_c1_refuses ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


failures:
    card::e03_t02_c1_refuses

test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests payment

running 1 test
test src/lib.rs - add (line 3) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

    #[test]
    fn e05_t03_c1_every_test_of_every_run_is_read() {
        let read: Vec<_> = read(OUTPUT)
            .unwrap()
            .into_iter()
            .map(|result| (result.name, result.outcome))
            .collect();
        let expected = [
            ("card::e03_t02_c1_refuses", Outcome::Failed),
            ("card::later", Outcome::Skipped),
            ("card::zero", Outcome::Passed),
            ("src/lib.rs - add (line 3)", Outcome::Passed),
        ];
        assert_eq!(read, expected.map(|(name, o)| (name.to_owned(), o)));
    }

    #[test]
    fn e05_t03_c2_output_that_breaks_off_is_refused_at_every_line() {
        let lines: Vec<&str> = OUTPUT.lines().collect();
        // The runs that this output holds: from the line that announces it to its result.
        let runs = [(4, 21), (23, 25), (29, 32)];
        for (first, last) in runs {
            assert!(lines[first - 1].starts_with("running "));
            assert!(lines[last - 1].starts_with("test result: "));
        }
        for length in 0..lines.len() {
            let result = read(&lines[..length].join("\n"));
            let breaks_off = |(first, last)| (first..last).contains(&length);
            let whole = length >= runs[0].0 && !runs.into_iter().any(breaks_off);
            assert_eq!(result.is_ok(), whole, "{length} lines: {result:?}");
        }
    }

    #[test]
    fn e05_t03_c2_output_that_does_not_add_up_is_refused() {
        let end = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out";
        for (text, line) in [
            (String::new(), 1),
            ("error: could not compile `payment`".to_owned(), 1),
            // Quiet output has no names.
            (format!("\nrunning 1 test\n.\n{end}"), 2),
            // A test printed into its own line.
            (format!("running 1 test\ntest a ... hello\nok\n{end}"), 1),
            (format!("running 2 tests\ntest a ... ok\n{end}"), 1),
            (format!("running 1 test\ntest a ... FAILED\n{end}"), 1),
            (
                format!("running 1 test\nrunning 1 test\ntest a ... ok\n{end}"),
                1,
            ),
        ] {
            let result = read(&text);
            assert_eq!(result.as_ref().map_err(|(at, _)| *at), Err(line), "{text}");
        }
    }
}
