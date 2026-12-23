//! GitHub through the program `gh`. It is started with an argument list and never through a
//! shell (decision record 0003); devflow keeps no token and sends nothing itself.

use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::git::{GitError, Repository};
use super::shell::OF_A_HOOK;
use crate::core::connection::{self, Connection, Gh, Local};
use crate::core::forge::{self, CodeHost, Forge};
use crate::core::sync::{Issue, Pull};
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
    number_of(&succeeded(
        dir,
        &["issue", "create", "--title", title, "--body", body],
    )?)
}

pub use crate::core::forge::{PullRequest, State};

/// The newest pull request that has `branch` as its head; `None` when it has none.
pub fn pull_request(dir: &Path, branch: &str) -> Result<Option<PullRequest>, String> {
    pull_request_with(dir, branch, None)
}

/// The same, only among the pull requests that go into `base`: a branch can have one into
/// `main` and one into `develop`.
pub fn pull_request_into(
    dir: &Path,
    branch: &str,
    base: &str,
) -> Result<Option<PullRequest>, String> {
    pull_request_with(dir, branch, Some(base))
}

fn pull_request_with(
    dir: &Path,
    branch: &str,
    base: Option<&str>,
) -> Result<Option<PullRequest>, String> {
    let template = r#"{{range .}}{{.number}} {{.state}} {{if .mergeCommit}}{{.mergeCommit.oid}}{{end}}{{"\n"}}{{end}}"#;
    let mut args = vec![
        "pr",
        "list",
        "--head",
        branch,
        "--state",
        "all",
        "--json",
        "number,state,mergeCommit",
        "--template",
        template,
    ];
    if let Some(base) = base {
        args.extend(["--base", base]);
    }
    let said = succeeded(dir, &args)?;
    let Some(line) = said.lines().next() else {
        return Ok(None);
    };
    let mut words = line.split_whitespace();
    let (Some(number), Some(state)) = (words.next(), words.next()) else {
        return Err(format!("`gh` answered '{line}', which is no pull request"));
    };
    let state = match state {
        "OPEN" => State::Open,
        "MERGED" => State::Merged,
        "CLOSED" => State::Closed,
        other => return Err(format!("`gh` named the state '{other}' of a pull request")),
    };
    let number = number
        .parse()
        .map_err(|_| format!("`gh` answered '{line}', which is no pull request"))?;
    Ok(Some(PullRequest {
        number,
        state,
        merge_commit: words.next().map(ToOwned::to_owned),
    }))
}

/// Opens a pull request and gives its number.
pub fn create_pull_request(
    dir: &Path,
    base: &str,
    head: &str,
    title: &str,
    body: &str,
) -> Result<u64, String> {
    let args = [
        "pr", "create", "--base", base, "--head", head, "--title", title, "--body", body,
    ];
    number_of(&succeeded(dir, &args)?)
}

/// Merges the pull request as one commit, only while its head is still `head_commit`.
pub fn squash_pull_request(
    dir: &Path,
    number: u64,
    head_commit: &str,
    subject: &str,
    body: &str,
) -> Result<(), String> {
    let number = number.to_string();
    let args = [
        "pr",
        "merge",
        &number,
        "--squash",
        "--match-head-commit",
        head_commit,
        "--subject",
        subject,
        "--body",
        body,
    ];
    succeeded(dir, &args).map(drop)
}

/// Merges the pull request with a merge commit, only while its head is still `head_commit`.
pub fn merge_pull_request(
    dir: &Path,
    number: u64,
    head_commit: &str,
    subject: &str,
    body: &str,
) -> Result<(), String> {
    let number = number.to_string();
    let args = [
        "pr",
        "merge",
        &number,
        "--merge",
        "--match-head-commit",
        head_commit,
        "--subject",
        subject,
        "--body",
        body,
    ];
    succeeded(dir, &args).map(drop)
}

/// Publishes the release of an existing tag with its notes and the files that go with it.
pub fn create_release(
    dir: &Path,
    tag: &str,
    title: &str,
    notes_file: &Path,
    assets: &[std::path::PathBuf],
) -> Result<(), String> {
    let notes = notes_file.to_string_lossy();
    let mut args = vec![
        "release",
        "create",
        tag,
        "--verify-tag",
        "--title",
        title,
        "--notes-file",
        &notes,
    ];
    let assets: Vec<String> = assets
        .iter()
        .map(|asset| asset.to_string_lossy().into_owned())
        .collect();
    args.extend(assets.iter().map(String::as_str));
    succeeded(dir, &args).map(drop)
}

/// What GitHub says about an issue.
pub fn issue_state(dir: &Path, number: u64) -> Result<Issue, String> {
    let number = number.to_string();
    let said = succeeded(
        dir,
        &[
            "issue", "view", &number, "--json", "state", "--jq", ".state",
        ],
    )?;
    match said.trim() {
        "OPEN" => Ok(Issue::Open),
        "CLOSED" => Ok(Issue::Closed),
        other => Err(format!("`gh` named the state '{other}' of an issue")),
    }
}

/// What GitHub says about a pull request.
pub fn pull_state(dir: &Path, number: u64) -> Result<Pull, String> {
    let number = number.to_string();
    let said = succeeded(
        dir,
        &["pr", "view", &number, "--json", "state", "--jq", ".state"],
    )?;
    match said.trim() {
        "OPEN" => Ok(Pull::Open),
        "MERGED" => Ok(Pull::Merged),
        "CLOSED" => Ok(Pull::Closed),
        other => Err(format!("`gh` named the state '{other}' of a pull request")),
    }
}

/// The branch that a pull request merges into.
pub fn pull_request_base(dir: &Path, number: u64) -> Result<String, String> {
    let number = number.to_string();
    let args = [
        "pr",
        "view",
        &number,
        "--json",
        "baseRefName",
        "--jq",
        ".baseRefName",
    ];
    let said = succeeded(dir, &args)?;
    match said.trim() {
        "" => Err("`gh` named no branch".to_owned()),
        base => Ok(base.to_owned()),
    }
}

/// Closes an issue as not planned.
pub fn close_issue_not_planned(dir: &Path, number: u64, comment: &str) -> Result<(), String> {
    let number = number.to_string();
    let args = [
        "issue",
        "close",
        &number,
        "--reason",
        "not planned",
        "--comment",
        comment,
    ];
    succeeded(dir, &args).map(drop)
}

pub fn close_issue(dir: &Path, number: u64, comment: &str) -> Result<(), String> {
    let number = number.to_string();
    succeeded(dir, &["issue", "close", &number, "--comment", comment]).map(drop)
}

/// The number at the end of an address such as `https://github.com/me/shop/issues/7`.
fn number_of(said: &str) -> Result<u64, String> {
    let address = said.lines().last().unwrap_or_default().trim();
    address
        .rsplit_once('/')
        .and_then(|(_, number)| number.parse().ok())
        .ok_or_else(|| format!("`gh` answered '{address}', which is no address of GitHub"))
}

/// What `gh` printed; the error is the first line of what it said when it failed.
fn succeeded(dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = run(dir, args).map_err(|error| format!("`gh` could not be started: {error}"))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(said
        .lines()
        .next()
        .unwrap_or("it gave no reason")
        .trim()
        .to_owned())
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

/// GitHub as a host of the contract. The functions above stay what they were; this only gives
/// them to the core under the names of the contract.
pub struct GitHub;

impl forge::Tracker for GitHub {
    fn create_issue(&self, dir: &Path, title: &str, body: &str) -> Result<u64, String> {
        create_issue(dir, title, body)
    }

    fn close_issue(&self, dir: &Path, number: u64, comment: &str) -> Result<(), String> {
        close_issue(dir, number, comment)
    }

    fn close_issue_not_planned(
        &self,
        dir: &Path,
        number: u64,
        comment: &str,
    ) -> Result<(), String> {
        close_issue_not_planned(dir, number, comment)
    }

    fn issue_state(&self, dir: &Path, number: u64) -> Result<Issue, String> {
        issue_state(dir, number)
    }
}

impl CodeHost for GitHub {
    fn find_pull_request(
        &self,
        dir: &Path,
        branch: &str,
        base: Option<&str>,
    ) -> Result<Option<PullRequest>, String> {
        pull_request_with(dir, branch, base)
    }

    fn create_pull_request(
        &self,
        dir: &Path,
        base: &str,
        head: &str,
        title: &str,
        body: &str,
    ) -> Result<u64, String> {
        create_pull_request(dir, base, head, title, body)
    }

    fn squash_pull_request(
        &self,
        dir: &Path,
        number: u64,
        head_commit: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String> {
        squash_pull_request(dir, number, head_commit, subject, body)
    }

    fn merge_pull_request(
        &self,
        dir: &Path,
        number: u64,
        head_commit: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String> {
        merge_pull_request(dir, number, head_commit, subject, body)
    }

    fn pull_state(&self, dir: &Path, number: u64) -> Result<Pull, String> {
        pull_state(dir, number)
    }

    fn pull_request_base(&self, dir: &Path, number: u64) -> Result<String, String> {
        pull_request_base(dir, number)
    }

    fn create_release(
        &self,
        dir: &Path,
        tag: &str,
        title: &str,
        notes_file: &Path,
        assets: &[std::path::PathBuf],
    ) -> Result<(), String> {
        create_release(dir, tag, title, notes_file, assets)
    }
}

impl Forge for GitHub {
    fn name(&self) -> &'static str {
        "github"
    }

    fn shown_name(&self) -> &'static str {
        "GitHub"
    }

    fn connection(&self, dir: &Path, has_remote: bool) -> Connection {
        match has_remote {
            false => Connection::Local(Local::NoRemote),
            true => probe(dir).into(),
        }
    }
}
