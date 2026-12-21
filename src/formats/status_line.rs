//! The line under the heading of an epic or a task: `status: planned | depends: none`.

/// The text with another value of `key` in line `number`; every other character stays.
/// `None` when that line has no such key.
pub fn with_value(text: &str, number: usize, key: &str, value: &str) -> Option<String> {
    let mut found = false;
    let lines = (1..).zip(text.split_inclusive('\n'));
    let text = lines
        .map(|(at, line)| {
            if at != number {
                return line.to_owned();
            }
            let content = line.trim_end_matches(['\r', '\n']);
            let parts = content.split('|').map(|part| {
                let start = part.len() - part.trim_start().len();
                let (blank, rest) = part.split_at(start);
                match rest.strip_prefix(key).filter(|rest| rest.starts_with(':')) {
                    Some(rest) => {
                        found = true;
                        let end = &rest[rest.trim_end().len()..];
                        let between = if value.is_empty() { "" } else { " " };
                        format!("{blank}{key}:{between}{value}{end}")
                    }
                    None => part.to_owned(),
                }
            });
            parts.collect::<Vec<_>>().join("|") + &line[content.len()..]
        })
        .collect();
    found.then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str =
        "## T01 a\r\nstatus: planned | issue: | branch: | depends: none\r\nstatus: planned";

    #[test]
    fn only_the_value_changes() {
        let text = with_value(TEXT, 2, "status", "blocked").unwrap();
        assert_eq!(text, TEXT.replacen("planned", "blocked", 1));
        let text = with_value(TEXT, 2, "branch", "x/y").unwrap();
        assert_eq!(text, TEXT.replacen("branch:", "branch: x/y", 1));
        assert_eq!(with_value(&text, 2, "branch", "").unwrap(), TEXT);
        let text = with_value(TEXT, 2, "depends", "T01").unwrap();
        assert_eq!(text, TEXT.replacen("none", "T01", 1));
    }

    #[test]
    fn a_line_without_the_key_is_no_success() {
        assert_eq!(with_value(TEXT, 1, "status", "blocked"), None);
        assert_eq!(with_value(TEXT, 9, "status", "blocked"), None);
        assert_eq!(with_value(TEXT, 2, "stat", "blocked"), None);
    }
}
