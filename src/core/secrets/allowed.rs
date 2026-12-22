//! The list of the findings that the developer has released. It is a file of the project, so a
//! false alarm is released once for every branch and every machine.

use super::Finding;

const HEAD: &str = "\
# False alarms of `devflow secrets scan`, written by `devflow secrets allow`.
# A line belongs to one text in one file. Remove it, and the finding comes back.
";

/// Says which findings are released.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Allowed(Vec<u64>);

impl Allowed {
    /// Reads the list. The error is the number of the first line that is none of it.
    pub fn read(text: &str) -> Result<Self, usize> {
        let mut marks = Vec::new();
        for (number, line) in (1_usize..).zip(text.lines()) {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let mark = line.split('\t').next().unwrap_or_default();
            let mark = u64::from_str_radix(mark, 16).map_err(|_| number)?;
            marks.push(mark);
        }
        Ok(Self(marks))
    }

    pub fn has(&self, finding: &Finding) -> bool {
        self.0.contains(&finding.mark)
    }
}

/// The list with one more finding.
pub fn with(list: Option<&str>, finding: &Finding, reason: &str) -> String {
    let mut text = list.unwrap_or(HEAD).to_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    // Only the first field counts; the others tell a reader what was released and why.
    let file = one_line(&finding.file.to_string_lossy());
    let reason = one_line(reason);
    text + &format!(
        "{:016x}\t{file}\t{}\t{reason}\n",
        finding.mark, finding.kind
    )
}

/// Text that goes into one line of a file.
pub fn one_line(text: &str) -> String {
    text.replace(char::is_control, " ").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::core::secrets::scan;

    #[test]
    fn e03_t05_c2_a_released_finding_is_one_text_in_one_file() {
        let secret = |end: &str| format!("password: hunter{end}");
        let find = |file: &str, text: String| scan(Path::new(file), text.as_bytes()).remove(0);
        let first = find("a\tb.yml", secret("22!"));
        let list = with(None, &first, "a test\nvalue ");
        assert!(list.ends_with("\ta b.yml\tpassword or key\ta test value\n"));
        assert!(!list.contains("hunter"));
        let allowed = Allowed::read(&list).unwrap();
        // It can move to another line.
        assert!(allowed.has(&find("a\tb.yml", format!("\n\n{}", secret("22!")))));
        assert!(!allowed.has(&find("a\tb.yml", secret("23!"))));
        assert!(!allowed.has(&find("b.yml", secret("22!"))));

        let second = find("b.yml", secret("22!"));
        let allowed = Allowed::read(&with(Some(list.trim_end()), &second, "b")).unwrap();
        assert!(allowed.has(&first) && allowed.has(&second));
    }

    #[test]
    fn a_line_that_is_no_entry_is_named() {
        assert_eq!(Allowed::read("# a\n\n<<<<<<< HEAD\n"), Err(3));
        assert_eq!(Allowed::read(""), Ok(Allowed::default()));
    }
}
