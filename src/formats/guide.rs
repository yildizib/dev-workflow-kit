//! The reader of the references in the agent guide, `AGENTS.md`.

/// A file or folder that the guide points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Counted from 1.
    pub line: usize,
    pub path: String,
}

/// Every target of a link that is not a web address, and every path in `code`.
/// Blocks between two lines of ``` hold commands and are left out.
pub fn references(text: &str) -> Vec<Reference> {
    let mut found = Vec::new();
    let mut in_block = false;
    for (line, content) in (1..).zip(text.lines()) {
        if content.trim_start().starts_with("```") {
            in_block = !in_block;
        } else if !in_block {
            // Outside `code` are the even parts, inside it the odd ones.
            let code = content.split('`').skip(1).step_by(2);
            let code = code.filter(|word| is_path(word));
            let paths = code.chain(links(content));
            found.extend(paths.map(|path| Reference {
                line,
                path: path.to_owned(),
            }));
        }
    }
    found
}

/// Names of branches and commands stand in `code` too, so only this counts as a path: a word
/// that ends with `/`, that has a `/` and a file extension, or that ends with `.md`.
fn is_path(word: &str) -> bool {
    let plain = |c: char| c.is_alphanumeric() || "/._-+".contains(c);
    if word.starts_with(['/', '-']) || !word.chars().all(plain) {
        return false;
    }
    let (folder, name) = word.rsplit_once('/').unwrap_or(("", word));
    if name.is_empty() {
        return !folder.is_empty();
    }
    let Some((_, extension)) = name.rsplit_once('.') else {
        return false;
    };
    extension == "md" || (!folder.is_empty() && extension.starts_with(char::is_alphabetic))
}

fn links(content: &str) -> impl Iterator<Item = &str> {
    content.split("](").skip(1).filter_map(|rest| {
        let target = rest.split([')', '#']).next()?.trim();
        let web = target.contains("://") || target.starts_with("mailto:");
        (!target.is_empty() && !web).then_some(target)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(text: &str) -> Vec<(usize, String)> {
        let found = references(text).into_iter();
        found.map(|found| (found.line, found.path)).collect()
    }

    #[test]
    fn finds_paths_in_code_and_in_links() {
        let text = "\
Read `docs/plan/plan.md`, `README.md` and `tests/functional/`.
```
cat docs/other.md `docs/other.md`
```
See [the design](docs/design.md#start) and [`a`](docs/a), `.devflow/config.yml`.
";
        let expected = [
            (1, "docs/plan/plan.md"),
            (1, "README.md"),
            (1, "tests/functional/"),
            (5, ".devflow/config.yml"),
            (5, "docs/design.md"),
            (5, "docs/a"),
        ];
        assert_eq!(
            paths(text),
            expected.map(|(line, path)| (line, path.to_owned()))
        );
    }

    #[test]
    fn leaves_everything_else_out() {
        for text in [
            "`main`, `gh-pages`, `feature/E01-T01-name`, `release/0.1.0`",
            "`cargo build`, `devflow status`, `Cargo.toml`, `/`, `--file/a.b`",
            "`docs/plan/<epic>/tasks.md`, `src/*.rs`, `/etc/hosts.conf`, `~/a.md`",
            "[site](https://example.com/a.md), [mail](mailto:a@example.com), [top](#top)",
            "docs/no-code.md",
            "",
        ] {
            assert_eq!(paths(text), [], "{text}");
        }
    }
}
