//! The reader of decision records, and of the places where a document names them.

/// What a text names a decision record by, for example `0006`.
const DIGITS: usize = 4;

/// The status of a decision record: what follows `Status:` in the first line that has it.
pub fn status(text: &str) -> Option<&str> {
    let status = text.lines().find_map(|line| line.strip_prefix("Status:"))?;
    Some(status.trim())
}

/// The number of a decision record, from the name of its file: `0006-code-structure.md`.
pub fn number(file: &str) -> Option<&str> {
    let is_record = file.ends_with(".md") && file.get(DIGITS..)?.starts_with('-');
    leading_number(file).filter(|_| is_record)
}

/// The decision records a text names, each once, with the line of its first place. They stand
/// after the words "decision record", also as a list, or in the name of a file.
pub fn named(text: &str) -> Vec<(usize, String)> {
    let plain = text.to_ascii_lowercase();
    let mut found: Vec<(usize, &str)> = Vec::new();
    for (start, words) in plain.match_indices("decision record") {
        found.extend(list(&plain, start + words.len()));
    }
    for (start, folder) in plain.match_indices("adr/") {
        let at = start + folder.len();
        found.extend(leading_number(&plain[at..]).map(|number| (at, number)));
    }
    found.sort_unstable();
    let mut named: Vec<(usize, String)> = Vec::new();
    for (at, number) in found {
        if !named.iter().any(|(_, other)| other == number) {
            let line = plain[..at].matches('\n').count() + 1;
            named.push((line, number.to_owned()));
        }
    }
    named
}

/// The numbers from `at` on, with the place of each, up to the first other word.
fn list(text: &str, mut at: usize) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    if text[at..].starts_with('s') {
        at += 1;
    }
    loop {
        let rest = &text[at..];
        if let Some(number) = leading_number(rest) {
            found.push((at, number));
            // The rest of a file name or of a link belongs to the number.
            let end = |c: char| c.is_whitespace() || c == ',';
            at += rest.find(end).unwrap_or(rest.len());
        } else if rest.starts_with("and ") {
            at += "and ".len();
        } else if let Some(c) = rest.chars().next().filter(|c| " \r\n,:([`".contains(*c)) {
            at += c.len_utf8();
        } else {
            return found;
        }
    }
}

/// Exactly four digits at the start.
fn leading_number(text: &str) -> Option<&str> {
    let end = text.find(|c: char| !c.is_ascii_digit());
    let number = &text[..end.unwrap_or(text.len())];
    (number.len() == DIGITS).then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_and_the_number_of_a_record_are_read() {
        let text = "# 0001: Rust\r\n\r\nStatus: accepted (2026-12-21)\r\n\r\nStatus: other\n";
        assert_eq!(status(text), Some("accepted (2026-12-21)"));
        assert_eq!(status("# 0001: Rust\n"), None);
        assert_eq!(number("0006-code-structure.md"), Some("0006"));
        for other in [
            "006-a.md",
            "00061-a.md",
            "0006.md",
            "0006-a.txt",
            "a.md",
            "çöğü.md",
        ] {
            assert_eq!(number(other), None, "{other}");
        }
    }

    #[test]
    fn records_are_found_in_lists_and_in_file_names() {
        let text = "\
Status: accepted (2026-12-21). Based on the decision records 0001, 0003,
0004 and 0005. In 2026 nothing else changed.
See [the layers](architecture/adr/0006-code-structure.md) and decision record 0001.
Decision record [0007](docs/architecture/adr/0007-mark.md), `0008-hooks.md`: read it.
The records 0009 and the decision recorded in 0010 are not named this way.
";
        let expected = [
            (1, "0001"),
            (1, "0003"),
            (2, "0004"),
            (2, "0005"),
            (3, "0006"),
            (4, "0007"),
            (4, "0008"),
        ];
        assert_eq!(
            named(text),
            expected.map(|(line, number)| (line, number.to_owned()))
        );
        for none in [
            "",
            "decision record",
            "decision records: ",
            "decision record 00012",
        ] {
            assert_eq!(named(none), [], "{none}");
        }
    }
}
