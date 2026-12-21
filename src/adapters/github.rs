//! GitHub through the program `gh`. It is started with an argument list and never through a
//! shell (decision record 0003); devflow keeps no token and sends nothing itself.

use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::git::{GitError, Repository};
use super::shell::OF_A_HOOK;
use crate::core::connection::{self, Connection, Gh};
use crate::formats::config::{Config, Tracker};

/// Whether the project is carried to GitHub, and whether GitHub answers now. Asks nothing of
/// GitHub for a project that is local only.
pub fn connection(repository: &Repository, config: &Config) -> Result<Connection, GitError> {
    let has_tracker = config.trackers.contains(&Tracker::Github);
    let has_remote = repository.remote()?.is_some();
    Ok(match connection::local(has_tracker, has_remote) {
        Some(local) => Connection::Local(local),
        None => probe(&repository.root).into(),
    })
}

/// One question that tells all: the repository of the remote, which needs the program, the login
/// and the connection.
fn probe(dir: &Path) -> Gh {
    let args = [
        "repo",
        "view",
        "--json",
        "nameWithOwner",
        "--jq",
        ".nameWithOwner",
    ];
    let Ok(output) = run(dir, &args) else {
        return Gh::Missing;
    };
    let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if output.status.success() && !said.is_empty() {
        return Gh::Reached(said);
    }
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    let lower = said.to_lowercase();
    if lower.contains("gh auth login") || lower.contains("not logged in") {
        return Gh::NotLoggedIn;
    }
    Gh::NotReached(said)
}

/// Opens an issue and gives its number. The error is what `gh` said, in one line.
pub fn create_issue(dir: &Path, title: &str, body: &str) -> Result<u64, String> {
    let output = run(dir, &["issue", "create", "--title", title, "--body", body])
        .map_err(|error| format!("`gh` could not be started: {error}"))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(said
            .lines()
            .next()
            .unwrap_or("it gave no reason")
            .trim()
            .to_owned());
    }
    // The address of the new issue is the last line.
    let said = String::from_utf8_lossy(&output.stdout);
    let address = said.lines().last().unwrap_or_default().trim();
    address
        .rsplit_once('/')
        .and_then(|(_, number)| number.parse().ok())
        .ok_or_else(|| format!("`gh` answered '{address}', which is no issue address"))
}

fn run(dir: &Path, args: &[&str]) -> io::Result<Output> {
    let mut command = Command::new("gh");
    command
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        // Nothing may wait for an answer that nobody gives.
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1");
    for name in OF_A_HOOK {
        command.env_remove(name);
    }
    command.output()
}
