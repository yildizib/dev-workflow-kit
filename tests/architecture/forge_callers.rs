//! The commands reach a host only through the contract of `core::forge` (decision record 0010):
//! they take its adapter from the registry and call no function of the adapter of a host.
use std::fs;
use std::io;
use std::path::Path;

/// The commands that have been moved to the contract so far. A command that is moved is added
/// here; the last task of the epic widens this to the whole of `src/cli` and `src/core`.
const MOVED: [&str; 5] = [
    "src/cli/task/finish.rs",
    "src/cli/task/issue.rs",
    "src/cli/epic/close.rs",
    "src/cli/epic/issue.rs",
    "src/cli/epic/cancel.rs",
];

#[test]
fn e22_t04_c1_the_commands_of_tasks_and_epics_call_no_function_of_a_host() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in MOVED {
        let text = fs::read_to_string(root.join(file))?;
        for (number, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            assert!(
                !lower.contains("github"),
                "{file}:{}: names a host: {line}",
                number + 1
            );
            assert!(
                !line.contains("adapters::github") && !line.contains("github::"),
                "{file}:{}: calls the adapter of a host: {line}",
                number + 1
            );
        }
        assert!(
            text.contains("forges::"),
            "{file} does not take its adapter from the registry"
        );
    }
    Ok(())
}

/// What may name a host in `src/core` and `src/cli` although no adapter is meant: the part of the
/// line, and the reason. A file of `None` is allowed in every file that has the part; a part of
/// `None` allows the whole file.
struct Allowed {
    file: Option<&'static str>,
    part: Option<&'static str>,
    reason: &'static str,
}

const ALLOWED: [Allowed; 4] = [
    Allowed {
        file: None,
        part: Some("gh-pages"),
        reason: "the branch of the pages is a permanent branch of the project, whatever the host",
    },
    Allowed {
        file: Some("src/core/migrate.rs"),
        part: Some(".github/ISSUE_TEMPLATE"),
        reason: "a file of the old kit, which `devflow migrate` recognises and takes over",
    },
    Allowed {
        file: Some("src/core/secrets/tokens.rs"),
        part: None,
        reason: "the forms of the secret tokens of a host are what the scan for secrets looks for",
    },
    Allowed {
        file: Some("src/cli/hook/pre_tool_use.rs"),
        part: Some("`gh pr merge"),
        reason: "the command that the hook looks at for the base of a merge, in a comment",
    },
];

/// The lines of `source` that name a host or call an adapter of one, outside the tests and the
/// allowlist. Each is the line with its number.
fn names_of_a_host(file: &str, source: &str) -> Vec<String> {
    let code = source.split("#[cfg(test)]").next().unwrap_or_default();
    let allowed: Vec<&Allowed> = ALLOWED
        .iter()
        .filter(|entry| entry.file.is_none_or(|name| name == file))
        .collect();
    if allowed.iter().any(|entry| entry.part.is_none()) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (number, line) in code.lines().enumerate() {
        let mut rest = line.to_owned();
        for entry in &allowed {
            if let Some(part) = entry.part {
                rest = rest.replace(part, "");
            }
        }
        let lower = rest.to_lowercase();
        let names_gh = lower
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == "gh");
        if lower.contains("github") || names_gh {
            found.push(format!("{file}:{}: {}", number + 1, line.trim()));
        }
    }
    found
}

fn rust_files(folder: &Path, found: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

#[test]
fn e22_t07_c1_a_test_finds_the_name_of_a_host_where_the_allowlist_does_not_let_it_pass()
-> io::Result<()> {
    // The scan itself: what it finds, and what the allowlist lets pass.
    assert_eq!(
        names_of_a_host("src/cli/x.rs", "use crate::adapters::github;").len(),
        1
    );
    assert_eq!(
        names_of_a_host("src/cli/x.rs", "let a = \"GitHub\";").len(),
        1
    );
    assert_eq!(
        names_of_a_host("src/core/x.rs", "run(\"gh\", args);").len(),
        1
    );
    assert!(names_of_a_host("src/core/x.rs", "let b = \"ghost\"; // a ghost").is_empty());
    assert!(names_of_a_host("src/core/kit.rs", "const PAGES: &str = \"gh-pages\";").is_empty());
    assert!(names_of_a_host("src/core/secrets/tokens.rs", "Form(\"GitHub\", \"ghp_\")").is_empty());
    assert_eq!(
        names_of_a_host("src/core/x.rs", "Form(\"GitHub\", \"ghp_\")").len(),
        1
    );
    // Every entry of the allowlist has its reason.
    assert!(ALLOWED.iter().all(|entry| !entry.reason.is_empty()));
    // The source: nothing in `src/core` or `src/cli` names a host, but what the list lets pass.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src/core"), &mut files)?;
    rust_files(&root.join("src/cli"), &mut files)?;
    let mut found = Vec::new();
    for path in files {
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        found.extend(names_of_a_host(&name, &fs::read_to_string(&path)?));
    }
    let top = root.join("src/cli.rs");
    found.extend(names_of_a_host("src/cli.rs", &fs::read_to_string(top)?));
    assert!(found.is_empty(), "these name a host:\n{}", found.join("\n"));
    Ok(())
}
