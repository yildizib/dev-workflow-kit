//! The reader and the frame of `product.md` (product document, 6.1).

use super::approval;
use super::terms::Mistake;

/// Every part, with the question it answers.
const PARTS: [(&str, &str); 6] = [
    ("User", "Who uses it, and in which situation?"),
    (
        "Problem",
        "Which problem does it solve, and how do they solve it today?",
    ),
    ("First release", "What is the one thing it must do?"),
    ("Out of scope", "What is left out on purpose?"),
    ("Success measure", "How will we know that it works?"),
    (
        "Critical core",
        "Which code would hurt most if it failed, for example a payment calculation?",
    ),
];

const OPEN: &str = "<!--";
const CLOSE: &str = "-->";

/// The file as `devflow product start` writes it.
pub fn frame() -> String {
    let mut text = "# Product\n\nStatus: draft\n".to_owned();
    for (part, question) in PARTS {
        text += &format!("\n## {part}\n\n{OPEN} {question} {CLOSE}\n");
    }
    text
}

/// Everything that is missing in the text of a `product.md`, in the order of its lines.
pub fn mistakes(text: &str) -> Vec<Mistake> {
    let mut mistakes: Vec<_> = approval::read(text).err().into_iter().collect();
    let visible = without_comments(text);
    for (part, question) in PARTS {
        let heading = format!("## {part}");
        let mut lines = (1..).zip(visible.lines());
        let Some((line, _)) = lines.find(|(_, line)| line.trim_end() == heading) else {
            mistakes.push((1, format!("the part '{heading}' is missing: {question}")));
            continue;
        };
        let mut content = lines
            .map(|(_, line)| line)
            .take_while(|line| !line.starts_with("# ") && !line.starts_with("## "));
        // A smaller heading, a dash or a line of dots is no answer.
        let is_answer =
            |line: &str| !line.starts_with('#') && line.contains(|c: char| c.is_alphanumeric());
        if !content.any(is_answer) {
            mistakes.push((line, format!("'{part}' is empty: {question}")));
        }
    }
    mistakes.sort_by_key(|(line, _)| *line);
    mistakes
}

/// The text a reader sees. The lines keep their numbers.
fn without_comments(text: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The frame with an answer below every question.
    fn complete() -> String {
        frame().replace("-->\n", "-->\n\nAn answer.\n")
    }

    #[test]
    fn e04_t05_c1_the_frame_has_a_heading_and_a_question_for_every_part() {
        let text = frame();
        assert_eq!(text.matches("\n## ").count(), 6);
        assert_eq!(text.matches("?").count(), 6);
        assert_eq!(approval::read(&text), Ok(None));
    }

    #[test]
    fn e04_t05_c2_every_empty_part_is_named_with_its_line() {
        let found = mistakes(&frame());
        let lines: Vec<_> = found.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [5, 9, 13, 17, 21, 25]);
        for ((_, message), (part, question)) in found.iter().zip(PARTS) {
            assert_eq!(*message, format!("'{part}' is empty: {question}"));
        }
        assert_eq!(mistakes(&complete()), []);
        assert_eq!(mistakes(&complete().replace('\n', "\r\n")), []);
        assert_eq!(mistakes("").len(), 7);
    }

    #[test]
    fn e04_t05_c2_what_only_looks_like_an_answer_is_none() {
        for empty in [
            "",
            "-",
            "...",
            "### Details",
            "<!-- later -->",
            "<!--\nlater\n-->",
        ] {
            let text = complete().replacen("An answer.", empty, 1);
            assert_eq!(mistakes(&text).len(), 1, "{empty}");
        }
        let missing = complete().replace("## Out of scope", "## Limits");
        let expected = "the part '## Out of scope' is missing: What is left out on purpose?";
        assert_eq!(mistakes(&missing), [(1, expected.to_owned())]);
        // A comment without an end hides everything after it.
        let open = complete().replacen("An answer.", "<!-- later", 1);
        assert_eq!(mistakes(&open).len(), 1);
        let open = complete() + "<!-- later";
        assert_eq!(mistakes(&open), []);
        for answer in ["- Çiçekçiler", "### Shops\n\nThey sell flowers."] {
            let text = complete().replacen("An answer.", answer, 1);
            assert_eq!(mistakes(&text), [], "{answer}");
        }
    }
}
