//! The small subset of YAML that devflow understands (decision record 0004): keys,
//! one level of nesting below them, plain values and lists.
//!
//! What this reader accepts means the same in every YAML reader. Everything else,
//! such as quotes, is refused and never guessed.

/// A key of the first level with what stands behind or below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub line: usize,
    pub key: String,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Nothing stands behind the key or below it.
    Empty,
    Plain(String),
    Map(Vec<Entry>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub line: usize,
    pub key: String,
    /// Can be empty.
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub line: usize,
    pub value: String,
}

/// Reads the text. An error is the line, counted from 1, and what is wrong there.
pub fn read(text: &str) -> Result<Vec<Section>, (usize, String)> {
    let mut sections: Vec<Section> = Vec::new();
    for (line, written) in (1..).zip(text.lines()) {
        let content = written.trim();
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        let at = |message| (line, message);
        match written.len() - written.trim_start().len() {
            0 => {
                let (key, value) = key_and_value(content).map_err(at)?;
                if sections.iter().any(|section| section.key == key) {
                    return Err(at(given_twice(&key)));
                }
                let value = if value.is_empty() {
                    Value::Empty
                } else {
                    Value::Plain(value)
                };
                sections.push(Section { line, key, value });
            }
            2 if written.starts_with("  ") => {
                let section = sections
                    .last_mut()
                    .ok_or_else(|| at("an indented line needs a key above it".to_owned()))?;
                add_below(section, line, content).map_err(at)?;
            }
            _ => {
                return Err(at(
                    "a line starts at the margin or with exactly two spaces".to_owned()
                ));
            }
        }
    }
    Ok(sections)
}

fn add_below(section: &mut Section, line: usize, content: &str) -> Result<(), String> {
    let mixed = |key| format!("'{key}' mixes two kinds of values");
    if content == "-" || content.starts_with("- ") {
        let value = plain(content[1..].trim_start())?;
        if value.is_empty() {
            return Err("an entry of a list is empty".to_owned());
        }
        let item = Item { line, value };
        match &mut section.value {
            Value::Empty => section.value = Value::List(vec![item]),
            Value::List(items) => items.push(item),
            _ => return Err(mixed(&section.key)),
        }
        return Ok(());
    }
    let (key, value) = key_and_value(content)?;
    let entry = Entry { line, key, value };
    match &mut section.value {
        Value::Empty => section.value = Value::Map(vec![entry]),
        Value::Map(entries) if entries.iter().any(|other| other.key == entry.key) => {
            return Err(given_twice(&entry.key));
        }
        Value::Map(entries) => entries.push(entry),
        _ => return Err(mixed(&section.key)),
    }
    Ok(())
}

fn given_twice(key: &str) -> String {
    format!("'{key}' is given twice")
}

fn key_and_value(content: &str) -> Result<(String, String), String> {
    let (key, value) = content
        .split_once(':')
        .filter(|(key, _)| {
            // Lower case letters and '_', and digits after the first sign.
            let mut signs = key.bytes();
            let first = signs
                .next()
                .is_some_and(|b| b.is_ascii_lowercase() || b == b'_');
            first && signs.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
        .filter(|(_, value)| value.is_empty() || value.starts_with(' '))
        .ok_or_else(|| format!("expected 'key: value', got '{content}'"))?;
    Ok((key.to_owned(), plain(value.trim_start())?))
}

/// A value without quotes, only when YAML reads it as exactly this text.
fn plain(value: &str) -> Result<String, String> {
    let refuse = |why: &str| {
        Err(format!(
            "the value '{value}' {why}; only plain values are read. \
             A command that needs it can stand in a script."
        ))
    };
    let mut chars = value.chars();
    let first = chars.next();
    if first.is_some_and(|c| "\"'[]{}&*!|>%@`#,".contains(c)) {
        return refuse("starts with a character that has a meaning in YAML");
    }
    if first.is_some_and(|c| "-?:".contains(c))
        && chars.next().is_none_or(|c| c.is_ascii_whitespace())
    {
        return refuse("starts with a character that has a meaning in YAML");
    }
    let mut pairs = value.chars().zip(value.chars().skip(1));
    if pairs
        .clone()
        .any(|(a, b)| a.is_ascii_whitespace() && b == '#')
    {
        return refuse("contains ' #', which starts a comment");
    }
    if value.ends_with(':') || pairs.any(|(a, b)| a == ':' && b.is_ascii_whitespace()) {
        return refuse("contains ': ', which starts another value");
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_plain_values_maps_and_lists() {
        let text = "\
# comment
setup: npm ci

checks:
  lint: a -- -D b:c#d
  # comment
  tests:
list:
  - one two
  - --three
empty:
";
        let sections = read(text).unwrap();
        let entry = |line, key: &str, value: &str| Entry {
            line,
            key: key.into(),
            value: value.into(),
        };
        let item = |line, value: &str| Item {
            line,
            value: value.into(),
        };
        let found: Vec<_> = sections
            .into_iter()
            .map(|s| (s.line, s.key, s.value))
            .collect();
        assert_eq!(
            found,
            [
                (2, "setup".into(), Value::Plain("npm ci".into())),
                (
                    4,
                    "checks".into(),
                    Value::Map(vec![
                        entry(5, "lint", "a -- -D b:c#d"),
                        entry(7, "tests", "")
                    ])
                ),
                (
                    8,
                    "list".into(),
                    Value::List(vec![item(9, "one two"), item(10, "--three")])
                ),
                (11, "empty".into(), Value::Empty),
            ]
        );
    }

    #[test]
    fn e02_t01_c2_everything_outside_the_subset_is_refused_with_its_line() {
        for (text, line, expected) in [
            ("a: \"b\"", 1, "starts with"),
            ("a: 'b'", 1, "starts with"),
            ("a: [b, c]", 1, "starts with"),
            ("a: {b: c}", 1, "starts with"),
            ("a: |", 1, "starts with"),
            ("a: &b c", 1, "starts with"),
            ("a: - b", 1, "starts with"),
            ("a: b # c", 1, "starts a comment"),
            ("a: b\t# c", 1, "starts a comment"),
            ("a: b: c", 1, "starts another value"),
            ("a: b:", 1, "starts another value"),
            ("a:b", 1, "expected 'key: value'"),
            ("---", 1, "expected 'key: value'"),
            ("- a", 1, "expected 'key: value'"),
            ("just text", 1, "expected 'key: value'"),
            ("Upper: a", 1, "expected 'key: value'"),
            ("1a: a", 1, "expected 'key: value'"),
            ("a:\n  b:\n    c: d", 3, "exactly two spaces"),
            ("a:\n\tb: c", 2, "exactly two spaces"),
            ("a:\n\t\tb: c", 2, "exactly two spaces"),
            ("  a: b", 1, "needs a key above it"),
            ("a: b\n  c: d", 2, "mixes"),
            ("a: b\n  - c", 2, "mixes"),
            ("a:\n  b: c\n  - d", 3, "mixes"),
            ("a:\n  - b\n  c: d", 3, "mixes"),
            ("a:\n  -", 2, "is empty"),
            ("a: b\n\na: c", 3, "'a' is given twice"),
            ("a:\n  b: c\n  b: d", 3, "'b' is given twice"),
        ] {
            let (found, message) = read(text).unwrap_err();
            assert_eq!(found, line, "{text}: {message}");
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
