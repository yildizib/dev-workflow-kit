//! A JUnit XML report. Only as much of XML is read as such a report uses.

use super::{Outcome, TestResult};
use crate::formats::terms::Mistake;

pub fn read(text: &str) -> Result<Vec<TestResult>, Mistake> {
    let mut reader = Reader { text, at: 0 };
    let mut results = Vec::new();
    let mut open: Vec<&str> = Vec::new();
    // The test case that is open.
    let mut case: Option<TestResult> = None;
    let mut has_root = false;
    while let Some(tag) = reader.next()? {
        let start = tag.at;
        let refuse = |message: String| Err((line_of(text, start), message));
        if tag.kind != Kind::End {
            if open.is_empty() {
                if has_root {
                    return refuse(format!("<{}> follows the end of the report", tag.name));
                }
                if !["testsuites", "testsuite"].contains(&tag.name) {
                    return refuse(format!(
                        "expected <testsuites> or <testsuite>, got <{}>",
                        tag.name
                    ));
                }
                has_root = true;
            }
            match (tag.name, &mut case) {
                ("testcase", None) => match tag.value("name") {
                    Some(name) => {
                        let outcome = did_not_run(&tag);
                        case = Some(TestResult { name, outcome });
                    }
                    None => return refuse("a <testcase> has no name".to_owned()),
                },
                ("testcase", Some(_)) => {
                    return refuse("a <testcase> lies in another one".to_owned());
                }
                ("failure" | "error", Some(case)) => case.outcome = Outcome::Failed,
                ("skipped", Some(case)) if case.outcome == Outcome::Passed => {
                    case.outcome = Outcome::Skipped;
                }
                _ => {}
            }
            open.push(tag.name);
        }
        if tag.kind != Kind::Start {
            if open.pop() != Some(tag.name) {
                return refuse(format!("</{}> ends nothing that is open", tag.name));
            }
            if tag.name == "testcase" {
                results.extend(case.take());
            }
        }
    }
    match open.last() {
        Some(name) => Err((
            text.lines().count().max(1),
            format!("the report breaks off: <{name}> has no end"),
        )),
        None if !has_root => Err((1, "the report is empty".to_owned())),
        None => Ok(results),
    }
}

/// Some tools list tests that did not run without the element `skipped`.
fn did_not_run(tag: &Tag) -> Outcome {
    let says = |name, values: &[&str]| {
        let value = tag.value(name).unwrap_or_default().to_lowercase();
        values.contains(&value.as_str())
    };
    if says("status", &["notrun", "skipped", "disabled"])
        || says("result", &["skipped", "suppressed"])
    {
        Outcome::Skipped
    } else {
        Outcome::Passed
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Kind {
    Start,
    End,
    /// `<skipped/>`
    Both,
}

struct Tag<'a> {
    at: usize,
    kind: Kind,
    name: &'a str,
    values: Vec<(&'a str, &'a str)>,
}

impl Tag<'_> {
    fn value(&self, name: &str) -> Option<String> {
        let mut values = self.values.iter();
        values.find_map(|(key, value)| (*key == name).then(|| plain(value)))
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next tag; text, comments and instructions are passed over.
    fn next(&mut self) -> Result<Option<Tag<'a>>, Mistake> {
        loop {
            let Some(found) = self.text[self.at..].find('<') else {
                return Ok(None);
            };
            self.at += found;
            let rest = &self.text[self.at..];
            let passed = [
                ("<!--", "-->"),
                ("<![CDATA[", "]]>"),
                ("<?", "?>"),
                ("<!", ">"),
            ];
            match passed.iter().find(|(start, _)| rest.starts_with(start)) {
                Some((start, end)) => {
                    let length = rest[start.len()..].find(end);
                    let length = length.ok_or_else(|| self.broken("breaks off here"))?;
                    self.at += start.len() + length + end.len();
                }
                None => return self.tag().map(Some),
            }
        }
    }

    fn tag(&mut self) -> Result<Tag<'a>, Mistake> {
        let at = self.at;
        let end = self.end_of_tag()?;
        let mut inside = &self.text[at + 1..end];
        self.at = end + 1;
        let broken = || (line_of(self.text, at), "broken tag".to_owned());
        let mut kind = Kind::Start;
        if let Some(rest) = inside.strip_prefix('/') {
            (kind, inside) = (Kind::End, rest);
        } else if let Some(rest) = inside.strip_suffix('/') {
            (kind, inside) = (Kind::Both, rest);
        }
        let length = inside.find(char::is_whitespace).unwrap_or(inside.len());
        let (name, mut rest) = inside.split_at(length);
        if name.is_empty() || name.contains(['"', '\'', '=', '<']) {
            return Err(broken());
        }
        let mut values = Vec::new();
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                break;
            }
            let (key, value) = rest.split_once('=').ok_or_else(broken)?;
            let value = value.trim_start();
            let quote = value.chars().next().filter(|char| "\"'".contains(*char));
            let quote = quote.ok_or_else(broken)?;
            let (value, after) = value[1..].split_once(quote).ok_or_else(broken)?;
            values.push((key.trim_end(), value));
            rest = after;
        }
        Ok(Tag {
            at,
            kind,
            name,
            values,
        })
    }

    /// The place of the next `>` that is not in a value.
    fn end_of_tag(&self) -> Result<usize, Mistake> {
        let mut quote = None;
        for (at, char) in self.text[self.at..].char_indices() {
            match (quote, char) {
                (None, '>') => return Ok(self.at + at),
                (None, '"' | '\'') => quote = Some(char),
                (Some(open), _) if open == char => quote = None,
                _ => {}
            }
        }
        Err(self.broken("breaks off here"))
    }

    fn broken(&self, what: &str) -> Mistake {
        (line_of(self.text, self.at), format!("the report {what}"))
    }
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// Replaces `&lt;` and its like. One that is not known stays as it is.
fn plain(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        out += &rest[..at];
        rest = &rest[at..];
        let known = rest.find(';').and_then(|end| {
            let char = match &rest[1..end] {
                "lt" => '<',
                "gt" => '>',
                "amp" => '&',
                "quot" => '"',
                "apos" => '\'',
                other => {
                    let number = other.strip_prefix('#')?;
                    let code = match number.strip_prefix('x') {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => number.parse(),
                    };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((char, end + 1))
        });
        let (char, length) = known.unwrap_or(('&', 1));
        out.push(char);
        rest = &rest[length..];
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::super::read;
    use super::*;

    const REPORT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- <testcase name="in a comment"/> -->
<testsuites tests="6">
  <testsuite name="card" tests="6">
    <testcase classname="Card" name="E03-T02-C1: a &lt;b&gt; &quot;c&quot; &#233;&#xe9; &x" time="0.1"/>
    <testcase name='refuses > "all"'>
      <failure message="a &lt; b"><![CDATA[</testcase><testcase name="fake"/>]]></failure>
      <skipped/>
    </testcase>
    <testcase name="crashes"><error/></testcase>
    <testcase name="later"><skipped message="soon"/></testcase>
    <testcase name="off" status="notrun" />
    <testcase name="prints"><system-out>a &amp; b</system-out></testcase>
  </testsuite>
</testsuites>
"#;

    #[test]
    fn e05_t03_c1_every_test_case_of_a_report_is_read() {
        let read: Vec<_> = read(REPORT)
            .unwrap()
            .into_iter()
            .map(|result| (result.name, result.outcome))
            .collect();
        let expected = [
            ("E03-T02-C1: a <b> \"c\" éé &x", Outcome::Passed),
            ("refuses > \"all\"", Outcome::Failed),
            ("crashes", Outcome::Failed),
            ("later", Outcome::Skipped),
            ("off", Outcome::Skipped),
            ("prints", Outcome::Passed),
        ];
        assert_eq!(read, expected.map(|(name, o)| (name.to_owned(), o)));
    }

    #[test]
    fn e05_t03_c2_a_report_that_breaks_off_is_refused_at_every_character() {
        let whole = REPORT.trim_end().len();
        for (length, _) in REPORT.char_indices().filter(|(at, _)| *at < whole) {
            assert!(read(&REPORT[..length]).is_err(), "{length}");
        }
        assert!(read(&REPORT[..whole]).is_ok());
    }

    #[test]
    fn e05_t03_c2_a_report_that_is_none_is_refused_with_its_line() {
        for (text, line, why) in [
            ("<html>\n</html>", 1, "got <html>"),
            ("<testsuite>\n<testcase/></testsuite>", 2, "no name"),
            ("<testsuite>\n\n</testsuites>", 3, "ends nothing"),
            ("<testsuite/>\n<testsuite/>", 2, "follows the end"),
            (
                "<testsuite>\n<testcase name=a/></testsuite>",
                2,
                "broken tag",
            ),
            ("<testsuite>\n<testcase name/></testsuite>", 2, "broken tag"),
            ("<testsuite>\n< /></testsuite>", 2, "broken tag"),
            (
                "<testsuite><testcase name='a'>\n<testcase name='b'/></testcase></testsuite>",
                2,
                "in another one",
            ),
        ] {
            let (at, message) = read(text).unwrap_err();
            assert_eq!(at, line, "{text}: {message}");
            assert!(message.contains(why), "{text}: {message}");
        }
    }
}
