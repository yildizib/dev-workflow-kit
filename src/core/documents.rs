//! The line `Documents:` of a task: what it has to change besides the code.

use std::path::{Path, PathBuf};

/// Says in the brackets behind a document that it needs no change.
const NO_CHANGE: &str = "no change:";

/// The documents that the task names, that it did not change, and for which it gives no reason.
pub fn missing<'a>(documents: &'a str, changed: &[PathBuf]) -> Vec<&'a str> {
    let entries = entries(documents).into_iter();
    let missing = entries.filter(|entry| {
        let (name, note) = entry.split_once('(').unwrap_or((entry, ""));
        let name = name.trim().trim_matches('`');
        let has_reason = note
            .split_once(NO_CHANGE)
            .is_some_and(|(_, reason)| reason.contains(|c: char| c.is_alphanumeric()));
        !name.is_empty()
            && !name.eq_ignore_ascii_case("none")
            && !has_reason
            && !changed.iter().any(|file| is_meant(name, file))
    });
    missing.collect()
}

/// The parts between commas; one inside brackets separates nothing.
fn entries(text: &str) -> Vec<&str> {
    let mut depth = 0_usize;
    let parts = text.split(move |char| {
        match char {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        char == ',' && depth == 0
    });
    parts
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Whether `name` means this file: its path, a folder above it, or its name with or without its
/// ending.
fn is_meant(name: &str, file: &Path) -> bool {
    let is = |part: Option<&std::ffi::OsStr>| {
        part.is_some_and(|part| part.to_string_lossy().eq_ignore_ascii_case(name))
    };
    file.starts_with(name) || is(file.file_name()) || is(file.file_stem())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e05_t08_c3_a_document_is_changed_or_has_a_reason() {
        let changed = [
            "README.md",
            "docs/architecture/adr/0009-bank.md",
            "src/a.rs",
        ];
        let changed = changed.map(PathBuf::from);
        for (documents, expected) in [
            ("none", &[][..]),
            ("none (it is internal)", &[]),
            ("README (task, status)", &[]),
            ("`README.md`, docs/architecture/adr, 0009-bank", &[]),
            (
                "AGENTS.md (start, build), README",
                &["AGENTS.md (start, build)"],
            ),
            ("`docs/product.md`", &["`docs/product.md`"]),
            ("AGENTS.md (no change: the command stays)", &[]),
            ("AGENTS.md (no change: )", &["AGENTS.md (no change: )"]),
            ("a decision, the guide", &["a decision", "the guide"]),
        ] {
            assert_eq!(missing(documents, &changed), expected, "{documents}");
        }
    }
}
