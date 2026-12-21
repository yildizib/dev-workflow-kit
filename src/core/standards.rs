//! The rules of the coding standards: they stand on decisions that are in force.

use super::kit::DECISIONS;
use crate::formats::decision;
use crate::formats::terms::Mistake;

/// The file of a decision record.
pub struct Record {
    pub file: String,
    pub text: String,
}

/// Everything that is wrong with the decision records that the text names.
pub fn mistakes(text: &str, records: &[Record]) -> Vec<Mistake> {
    let named = decision::named(text);
    if named.is_empty() {
        let message = "the coding standards name no decision record; expected for example \
                       'Based on the decision records 0001 and 0002.'";
        return vec![(1, message.to_owned())];
    }
    let wrong = |(line, number): (usize, String)| Some((line, problem(&number, records)?));
    named.into_iter().filter_map(wrong).collect()
}

fn problem(number: &str, records: &[Record]) -> Option<String> {
    let mut found = records
        .iter()
        .filter(|record| decision::number(&record.file) == Some(number));
    let Some(record) = found.next() else {
        return Some(format!("decision record {number} is not in {DECISIONS}"));
    };
    if let Some(other) = found.next() {
        return Some(format!(
            "decision record {number} is there twice: {} and {}",
            record.file, other.file
        ));
    }
    let file = &record.file;
    match decision::status(&record.text) {
        None => Some(format!(
            "decision record {number} has no status; expected a line 'Status: accepted (<date>)' in {file}"
        )),
        Some(status) if is_in_force(status) => None,
        Some(status) => Some(format!(
            "decision record {number} is not in force; its status is '{status}'"
        )),
    }
}

/// `accepted`, also with its date behind it.
fn is_in_force(status: &str) -> bool {
    status
        .strip_prefix("accepted")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" ("))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str, records: &[(&str, &str)]) -> Vec<String> {
        let records: Vec<_> = records
            .iter()
            .map(|(file, status)| Record {
                file: (*file).to_owned(),
                text: format!("# Title\n\n{status}\n"),
            })
            .collect();
        let mistakes = mistakes(text, &records).into_iter();
        mistakes
            .map(|(line, text)| format!("{line}: {text}"))
            .collect()
    }

    #[test]
    fn e04_t02_c1_only_records_in_force_are_accepted() {
        let text = "# Coding standards\n\nBased on the decision records 0001 and 0002.\n";
        let first = ("0001-a.md", "Status: accepted (2026-12-21)");
        assert_eq!(
            found(text, &[first, ("0002-b.md", "Status: accepted")]),
            [""; 0]
        );
        for (status, expected) in [
            (
                "Status: replaced by 0003",
                "3: decision record 0002 is not in force; its status is 'replaced by 0003'",
            ),
            (
                "Status: accepted, replaced by 0003",
                "3: decision record 0002 is not in force",
            ),
            ("Status: draft", "3: decision record 0002 is not in force"),
            ("Status:", "3: decision record 0002 is not in force"),
            ("No status", "3: decision record 0002 has no status"),
        ] {
            let found = found(text, &[first, ("0002-b.md", status)]);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].starts_with(expected), "{found:?}");
        }
        let missing = ["3: decision record 0002 is not in docs/architecture/adr"];
        assert_eq!(found(text, &[first]), missing);
        let twice = [first, ("0002-b.md", first.1), ("0002-c.md", first.1)];
        let expected = ["3: decision record 0002 is there twice: 0002-b.md and 0002-c.md"];
        assert_eq!(found(text, &twice), expected);
    }

    #[test]
    fn e04_t02_c1_standards_that_name_no_record_are_refused() {
        let found = found("# Coding standards\n", &[]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("1: the coding standards name no decision"),
            "{found:?}"
        );
    }
}
