//! The plain lines in which the command of a project says what each test did.

use super::{Outcome, TestResult};

const WORDS: [(&str, Outcome); 3] = [
    ("passed", Outcome::Passed),
    ("failed", Outcome::Failed),
    ("skipped", Outcome::Skipped),
];

/// Reads `passed <test>`, `failed <test>` and `skipped <test>`. Every other line is left alone.
pub fn read(text: &str) -> Vec<TestResult> {
    text.lines().filter_map(result).collect()
}

fn result(line: &str) -> Option<TestResult> {
    let (word, name) = line.split_once(' ')?;
    let (_, outcome) = WORDS.into_iter().find(|(known, _)| *known == word)?;
    let name = name.trim();
    (!name.is_empty()).then(|| TestResult {
        name: name.to_owned(),
        outcome,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e27_t01_c1_only_the_lines_of_a_test_are_read() {
        let text = "Building the app\n\
                    passed card::e03_t02_c1_refuses\r\n\
                    failed E03-T02-C2: shows the card \n\
                    skipped later\n\
                    \x20 passed indented\n\
                    passed\n\
                    passed  \n\
                    Passed shouted\n\
                    passed: with a colon\n\
                    3 passed today\n";
        let read: Vec<_> = read(text)
            .into_iter()
            .map(|test| (test.name, test.outcome))
            .collect();
        let expected = [
            ("card::e03_t02_c1_refuses", Outcome::Passed),
            ("E03-T02-C2: shows the card", Outcome::Failed),
            ("later", Outcome::Skipped),
        ];
        assert_eq!(read, expected.map(|(name, is)| (name.to_owned(), is)));
    }
}
