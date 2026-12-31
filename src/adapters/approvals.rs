//! The marks of the approvals, in the git folder that all worktrees share, where the hook and
//! the commands of every copy of the project find them (see `core::approvals`).

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::git::Repository;
use crate::core::approvals as rules;
use crate::core::kit::{EPICS, PLAN, PRODUCT};

/// The marks of the questions that the hook asked.
const PENDING: &str = "pending";
/// The marks of the commands that began and have not ended well.
const STARTED: &str = "started";

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn folder(repository: &Repository) -> io::Result<PathBuf> {
    let common = repository.common_folder().map_err(io::Error::other)?;
    Ok(common.join("devflow").join("approvals"))
}

fn marks(repository: &Repository, name: &str) -> io::Result<Vec<(u64, String)>> {
    match fs::read_to_string(folder(repository)?.join(name)) {
        Ok(text) => Ok(rules::read(&text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn store(repository: &Repository, name: &str, marks: &[(u64, String)]) -> io::Result<()> {
    let folder = folder(repository)?;
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(name), rules::write(marks))
}

/// What the developer approves: the documents of the product, the plan and every epic, without
/// the lines that the approval itself writes. A file that is not there counts as empty.
pub fn content(repository: &Repository) -> io::Result<String> {
    let root = &repository.root;
    let mut files = vec![PRODUCT.to_owned(), PLAN.to_owned()];
    let mut epics: Vec<String> = match fs::read_dir(root.join(EPICS)) {
        Ok(entries) => entries
            .filter_map(|entry| {
                let entry = entry.ok()?;
                // `plan.md` stands beside the folders of the epics.
                entry.path().is_dir().then_some(())?;
                Some(entry.file_name().to_str()?.to_owned())
            })
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error),
    };
    epics.sort();
    for epic in epics {
        files.push(format!("{EPICS}/{epic}/epic.md"));
        files.push(format!("{EPICS}/{epic}/tasks.md"));
    }
    let mut all = String::new();
    for file in files {
        match fs::read_to_string(root.join(&file)) {
            Ok(text) => {
                all.push_str(&format!(
                    "== {file}\n{}",
                    rules::without_written_lines(&text)
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(all)
}

/// The key of a command, for the content that the documents have now.
pub fn key(repository: &Repository, words: &[String]) -> io::Result<String> {
    Ok(rules::key(words, &content(repository)?))
}

/// The hook asked the developer for the command with this key.
pub fn leave_pending(repository: &Repository, key: &str) -> io::Result<()> {
    let now = now();
    let mut all = rules::kept(
        marks(repository, PENDING)?,
        Some(key),
        now,
        rules::VALID_SECONDS,
    );
    all.push((now, key.to_owned()));
    store(repository, PENDING, &all)
}

/// Whether a command with this key began before and stopped half way.
pub fn is_started(repository: &Repository, key: &str) -> io::Result<bool> {
    Ok(marks(repository, STARTED)?
        .iter()
        .any(|(_, one)| one == key))
}

/// A command with this key begins. `true` when the hook asked for it in the last minutes, or
/// when it began before and stopped half way; the question is used up and the command is marked
/// as started.
pub fn begin(repository: &Repository, key: &str) -> io::Result<bool> {
    let now = now();
    let pending = marks(repository, PENDING)?;
    let was_started = is_started(repository, key)?;
    if !was_started && !rules::is_fresh(&pending, key, now) {
        return Ok(false);
    }
    store(
        repository,
        PENDING,
        &rules::kept(pending, Some(key), now, rules::VALID_SECONDS),
    )?;
    let mut started = rules::kept(
        marks(repository, STARTED)?,
        Some(key),
        now,
        rules::KEPT_SECONDS,
    );
    started.push((now, key.to_owned()));
    store(repository, STARTED, &started)?;
    Ok(true)
}

/// A command ended well: its mark is used up, and the next run is asked again.
pub fn end(repository: &Repository, key: &str) -> io::Result<()> {
    let now = now();
    for name in [PENDING, STARTED] {
        let left = rules::kept(
            marks(repository, name)?,
            Some(key),
            now,
            rules::KEPT_SECONDS,
        );
        store(repository, name, &left)?;
    }
    Ok(())
}
