//! What the documents of a project have in common: a line `Status: ...`, parts under headings of
//! the second level, and questions in comments that a reader does not see.

const LABEL: &str = "Status:";
const OPEN: &str = "<!--";
const CLOSE: &str = "-->";

/// The first line that has a status, and what it says.
pub fn status(text: &str) -> Option<(usize, &str)> {
    let mut lines = (1..).zip(text.lines());
    lines.find_map(|(number, line)| Some((number, line.strip_prefix(LABEL)?.trim())))
}

/// The text with another status. Without a status line nothing changes.
pub fn with_status(text: &str, status: &str) -> String {
    let Some((at, _)) = self::status(text) else {
        return text.to_owned();
    };
    let lines = (1..).zip(text.split_inclusive('\n'));
    lines
        .map(|(number, line)| {
            if number != at {
                return line.to_owned();
            }
            let end = &line[line.trim_end_matches(['\r', '\n']).len()..];
            format!("{LABEL} {status}{end}")
        })
        .collect()
}

/// A new document: every part with the question it answers.
pub fn frame(title: &str, status: &str, parts: &[(&str, &str)]) -> String {
    let mut text = format!("# {title}\n\n{LABEL} {status}\n");
    for (part, question) in parts {
        text += &format!("\n## {part}\n\n{OPEN} {question} {CLOSE}\n");
    }
    text
}

/// The text without its comments. The lines keep their numbers.
pub fn visible(text: &str) -> String {
    let mut visible = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(OPEN) {
        visible += before;
        // A comment without an end goes on to the end of the file.
        let (comment, after) = after.split_once(CLOSE).unwrap_or((after, ""));
        visible.extend(comment.chars().filter(|c| *c == '\n'));
        rest = after;
    }
    visible + rest
}

/// The line of the heading `## <name>`, and the lines that say something below it: smaller
/// headings, dashes and lines of dots do not.
pub fn part<'a>(visible: &'a str, name: &str) -> Option<(usize, Vec<&'a str>)> {
    let is_heading = |line: &str| {
        line.strip_prefix("## ")
            .is_some_and(|heading| heading.trim_end() == name)
    };
    let mut lines = (1..).zip(visible.lines());
    let (number, _) = lines.find(|(_, line)| is_heading(line))?;
    let content = lines
        .map(|(_, line)| line)
        .take_while(|line| !line.starts_with("# ") && !line.starts_with("## "))
        .filter(|line| !line.starts_with('#') && line.contains(|c: char| c.is_alphanumeric()));
    Some((number, content.collect()))
}
