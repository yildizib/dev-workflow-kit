//! GitHub through the program `gh`. It is started with an argument list and never through a
//! shell (decision record 0003); devflow keeps no token and sends nothing itself.

use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::shell::OF_A_HOOK;
use crate::core::connection::{Connection, Local, Offline, Reached};
use crate::core::forge::{self, CodeHost, Effect, Forge, HostProgram};
use crate::core::rights::Right;
use crate::core::sync::{Issue, Pull};

/// What the program `gh` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Gh {
    /// It cannot be started: it is not installed, or not in the path.
    Missing,
    NotLoggedIn,
    /// It is there and logged in, but the repository did not answer; the text is what it said.
    NotReached(String),
    /// The name of the repository, such as `owner/name`.
    Reached(String),
}

const SHOWN_NAME: &str = "GitHub";

impl From<Gh> for Connection {
    fn from(gh: Gh) -> Self {
        let offline = |why: String| {
            Self::Offline(Offline {
                host: SHOWN_NAME.to_owned(),
                why,
            })
        };
        match gh {
            Gh::Missing => offline(
                "the program `gh` was not found. Install it (https://cli.github.com) and run \
                 `devflow sync status` again."
                    .to_owned(),
            ),
            Gh::NotLoggedIn => offline(
                "`gh` is not logged in. Run `gh auth login`, then `devflow sync status`."
                    .to_owned(),
            ),
            Gh::NotReached(said) => {
                let said = said.lines().next().unwrap_or_default().trim();
                offline(format!(
                    "{SHOWN_NAME} did not answer ({said}). Check the connection and the remote, \
                     then run `devflow sync status`."
                ))
            }
            Gh::Reached(repository) => Self::Connected(Reached {
                host: SHOWN_NAME.to_owned(),
                repository,
            }),
        }
    }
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
        SHOWN_NAME
    }

    fn connection(&self, dir: &Path, has_remote: bool) -> Connection {
        match has_remote {
            false => Connection::Local(Local::NoRemote),
            true => probe(dir).into(),
        }
    }

    fn host_program(&self) -> Option<&dyn HostProgram> {
        Some(self)
    }

    fn newest_devflow_release(&self) -> Option<String> {
        Some(format!("{DEVFLOW_REPOSITORY}/releases/latest"))
    }

    fn devflow_release_files(&self, version: &str) -> Option<String> {
        Some(format!("{DEVFLOW_REPOSITORY}/releases/download/v{version}"))
    }
}

/// Where the releases of devflow itself are.
const DEVFLOW_REPOSITORY: &str = "https://github.com/yildizib/dev-workflow-kit";

/// The program `gh`: which of its commands only read, which write, which merge into a permanent
/// branch, and which can write anything.
impl HostProgram for GitHub {
    fn program(&self) -> &'static str {
        "gh"
    }

    fn effect(&self, group: &str, action: Option<&str>) -> Effect {
        let writes = |right| Effect::Writes {
            right,
            proof: false,
        };
        match (group, action) {
            ("issue", Some("create")) => writes(Right::IssueOpen),
            (
                "issue",
                Some(
                    "edit" | "comment" | "reopen" | "transfer" | "pin" | "unpin" | "lock"
                    | "unlock",
                ),
            ) => writes(Right::IssueUpdate),
            ("issue", Some("close")) => writes(Right::IssueClose),
            ("pr", Some("create")) => Effect::Writes {
                right: Right::PullRequestOpen,
                proof: true,
            },
            ("pr", Some("edit" | "comment" | "ready" | "review" | "reopen" | "update-branch")) => {
                writes(Right::PullRequestUpdate)
            }
            ("pr", Some("close")) => writes(Right::PullRequestClose),
            ("pr", Some("merge")) => Effect::Merges {
                right: Right::PullRequestMerge,
                permanent: &["main", "gh-pages"],
                said: "merging into `main` and `gh-pages`",
            },
            ("issue", Some("view" | "list" | "status"))
            | ("pr", Some("view" | "list" | "status" | "diff" | "checks"))
            | ("release", Some("view" | "list" | "download"))
            | ("repo", Some("view" | "list" | "clone"))
            | ("auth", Some("status"))
            | ("run", Some("view" | "list" | "watch")) => Effect::Reads,
            ("release", _) => Effect::Developer("releases"),
            ("api", _) => Effect::Anything("a call of the API can write anything"),
            _ => Effect::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e06_t01_c1_the_state_is_one_of_three_and_each_names_the_next_step() {
        let states = [
            Connection::Local(Local::NoTracker(
                "`trackers: github` to connect GitHub".to_owned(),
            )),
            Connection::Local(Local::NoRemote),
            Gh::Missing.into(),
            Gh::NotLoggedIn.into(),
            Gh::NotReached("no route\nmore".to_owned()).into(),
        ];
        let next = [
            "trackers: github",
            "git remote add",
            "Install it",
            "gh auth login",
            "Check",
        ];
        for (state, step) in states.iter().zip(next) {
            let text = state.to_string();
            assert!(text.contains(step), "{text}");
            assert!(!state.is_connected(), "{text}");
        }
        assert!(states[4].to_string().contains("(no route)"));
        let connected: Connection = Gh::Reached("me/shop".to_owned()).into();
        assert!(connected.is_connected());
        assert_eq!(connected.to_string(), "connected: GitHub, me/shop.");
    }

    #[test]
    fn e22_t02_c1_github_is_found_by_its_name_and_asks_nothing_of_gh_without_a_remote() {
        let forge = super::super::forges::find("github").unwrap();
        assert_eq!((forge.name(), forge.shown_name()), ("github", "GitHub"));
        // No remote: the answer is known, and the program `gh` is not started.
        let connection = forge.connection(Path::new("/nonexistent"), false);
        assert_eq!(connection, Connection::Local(Local::NoRemote));
    }

    #[test]
    fn e22_t02_c2_the_words_of_gh_are_worded_by_the_adapter() {
        let missing = Connection::from(Gh::Missing).to_string();
        assert_eq!(
            missing,
            "offline: the program `gh` was not found. Install it (https://cli.github.com) and \
             run `devflow sync status` again. The work goes on here; what needs GitHub is \
             recorded as pending."
        );
        let logged_out = Connection::from(Gh::NotLoggedIn).to_string();
        assert_eq!(
            logged_out,
            "offline: `gh` is not logged in. Run `gh auth login`, then `devflow sync status`. \
             The work goes on here; what needs GitHub is recorded as pending."
        );
    }

    #[test]
    fn e22_t06_c1_the_adapter_names_its_program_and_says_what_each_command_does() {
        let host = GitHub;
        assert_eq!(host.program(), "gh");
        let writes = |right| Effect::Writes {
            right,
            proof: false,
        };
        assert_eq!(host.effect("issue", Some("view")), Effect::Reads);
        assert_eq!(host.effect("pr", Some("diff")), Effect::Reads);
        assert_eq!(
            host.effect("issue", Some("create")),
            writes(Right::IssueOpen)
        );
        assert_eq!(
            host.effect("pr", Some("create")),
            Effect::Writes {
                right: Right::PullRequestOpen,
                proof: true
            }
        );
        assert!(matches!(
            host.effect("pr", Some("merge")),
            Effect::Merges { permanent, .. } if permanent == ["main", "gh-pages"]
        ));
        assert_eq!(
            host.effect("release", Some("create")),
            Effect::Developer("releases")
        );
        assert!(matches!(host.effect("api", None), Effect::Anything(_)));
        assert_eq!(host.effect("gist", Some("create")), Effect::Unknown);
    }
}
