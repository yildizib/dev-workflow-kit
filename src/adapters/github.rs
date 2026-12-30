//! GitHub through the program `gh`. It is started with an argument list and never through a
//! shell (decision record 0003); devflow keeps no token and sends nothing itself.

use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::shell::OF_A_HOOK;
use crate::core::connection::{Connection, Local, Offline, Reached};
use crate::core::forge::{self, CodeHost, Effect, Forge, HostFile, HostProgram, PullEnds, RunEnd};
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

/// The workflow that builds the release of a tag.
const WORKFLOW: &str = "release.yml";

/// The seconds between two looks at a run.
const LOOK_EVERY: u64 = 10;

/// Adds files to the release of `tag`; one with the same name is replaced.
pub fn add_release_files(
    dir: &Path,
    tag: &str,
    assets: &[std::path::PathBuf],
) -> Result<(), String> {
    let assets: Vec<_> = assets.iter().map(|asset| asset.to_string_lossy()).collect();
    let mut args = vec!["release", "upload", tag, "--clobber"];
    args.extend(assets.iter().map(|asset| &**asset));
    succeeded(dir, &args).map(drop)
}

/// Starts the workflow that builds the release of `tag`, with the tag as its input, and gives the
/// number of its run. `gh` does not say it in every version, so it is the run that is newer than
/// every run of the tag before.
pub fn start_run(dir: &Path, tag: &str, seconds: u64) -> Result<Option<u64>, String> {
    let ask = |args: &[&str]| succeeded(dir, args);
    start_with(&ask, &pause, tag, seconds)
}

/// Waits up to `seconds` for the run `run` of the workflow for `tag`.
pub fn wait_for_run(dir: &Path, tag: &str, run: u64, seconds: u64) -> Result<RunEnd, String> {
    let ask = |args: &[&str]| succeeded(dir, args);
    wait_with(&ask, &pause, tag, run, seconds)
}

fn pause(seconds: u64) {
    std::thread::sleep(std::time::Duration::from_secs(seconds));
}

/// The way to ask `gh` and the way to pause are given, so that no process and no time is needed
/// to test what starts and waits.
type Ask<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;
type Pause<'a> = &'a dyn Fn(u64);

/// A run of the workflow: its number, and how it ended when it did.
struct Run {
    number: u64,
    end: Option<RunEnd>,
}

/// The newest runs of the workflow for `tag`.
fn runs(ask: Ask, tag: &str) -> Result<Vec<Run>, String> {
    let said = ask(&[
        "run",
        "list",
        "--workflow",
        WORKFLOW,
        "--branch",
        tag,
        "--limit",
        "20",
        "--json",
        "databaseId,status,conclusion",
        "--jq",
        ".[] | \"\\(.databaseId) \\(.status) \\(.conclusion)\"",
    ])?;
    said.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut words = line.split_whitespace();
            let number = words.next().and_then(|word| word.parse().ok());
            let number = number.ok_or_else(|| format!("'{line}' names no run"))?;
            let end = match (words.next(), words.next()) {
                (Some("completed"), Some("success")) => Some(RunEnd::Passed),
                (Some("completed"), other) => {
                    let how = other.unwrap_or("without a result");
                    Some(RunEnd::Failed(format!("the run ended: {how}")))
                }
                _ => None,
            };
            Ok(Run { number, end })
        })
        .collect()
}

/// Looks every few seconds until `look` finds something or the time is over.
fn look_until<T>(
    pause: Pause,
    seconds: u64,
    look: &dyn Fn() -> Result<Option<T>, String>,
) -> Result<Option<T>, String> {
    let mut left = seconds;
    loop {
        if let Some(found) = look()? {
            return Ok(Some(found));
        }
        if left == 0 {
            return Ok(None);
        }
        let step = left.min(LOOK_EVERY);
        pause(step);
        left -= step;
    }
}

fn start_with(ask: Ask, pause: Pause, tag: &str, seconds: u64) -> Result<Option<u64>, String> {
    let newest = || -> Result<Option<u64>, String> {
        Ok(runs(ask, tag)?.iter().map(|run| run.number).max())
    };
    let before = newest()?;
    let input = format!("tag={tag}");
    ask(&["workflow", "run", WORKFLOW, "--ref", tag, "-f", &input])?;
    look_until(pause, seconds, &|| {
        Ok(newest()?.filter(|number| Some(*number) > before))
    })
}

fn wait_with(
    ask: Ask,
    pause: Pause,
    tag: &str,
    number: u64,
    seconds: u64,
) -> Result<RunEnd, String> {
    let end = look_until(pause, seconds, &|| {
        let runs = runs(ask, tag)?;
        let run = runs.into_iter().find(|run| run.number == number);
        Ok(run.map_or(Some(RunEnd::NoRun), |run| run.end))
    })?;
    Ok(end.unwrap_or(RunEnd::Unfinished))
}

/// The files that the release of `tag` holds; `None` when GitHub has no such release.
pub fn release_files(dir: &Path, tag: &str) -> Result<Option<Vec<String>>, String> {
    files_with(&|args| succeeded(dir, args), tag)
}

fn files_with(
    ask: &dyn Fn(&[&str]) -> Result<String, String>,
    tag: &str,
) -> Result<Option<Vec<String>>, String> {
    let args = [
        "release",
        "view",
        tag,
        "--json",
        "assets",
        "--jq",
        ".assets[].name",
    ];
    match ask(&args) {
        Ok(said) => Ok(Some(said.lines().map(str::to_owned).collect())),
        Err(reason) if reason.to_lowercase().contains("not found") => Ok(None),
        Err(reason) => Err(reason),
    }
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

/// The branch that a pull request merges into and the branch that it comes from, by one call.
pub fn pull_request_ends(dir: &Path, number: u64) -> Result<PullEnds, String> {
    let number = number.to_string();
    let args = [
        "pr",
        "view",
        &number,
        "--json",
        "baseRefName,headRefName",
        "--jq",
        ".baseRefName, .headRefName",
    ];
    let said = succeeded(dir, &args)?;
    let mut names = said.lines().map(str::trim);
    match (names.next(), names.next()) {
        (Some(base), Some(head)) if !base.is_empty() && !head.is_empty() => Ok(PullEnds {
            base: base.to_owned(),
            head: head.to_owned(),
        }),
        _ => Err("`gh` named no base and head branch".to_owned()),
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

    fn pull_request_ends(&self, dir: &Path, number: u64) -> Result<PullEnds, String> {
        pull_request_ends(dir, number)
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

    fn add_release_files(
        &self,
        dir: &Path,
        tag: &str,
        assets: &[std::path::PathBuf],
    ) -> Result<(), String> {
        add_release_files(dir, tag, assets)
    }

    fn start_run(&self, dir: &Path, tag: &str, seconds: u64) -> Result<Option<u64>, String> {
        start_run(dir, tag, seconds)
    }

    fn wait_for_run(
        &self,
        dir: &Path,
        tag: &str,
        run: u64,
        seconds: u64,
    ) -> Result<RunEnd, String> {
        wait_for_run(dir, tag, run, seconds)
    }

    fn release_files(&self, dir: &Path, tag: &str) -> Result<Option<Vec<String>>, String> {
        release_files(dir, tag)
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

    fn host_files(&self) -> Vec<HostFile> {
        vec![HostFile {
            path: WORKFLOW_PATH,
            text: WORKFLOW_TEXT,
            older: &OLDER_WORKFLOWS,
        }]
    }

    fn newest_devflow_release(&self) -> Option<String> {
        Some(format!("{DEVFLOW_REPOSITORY}/releases/latest"))
    }

    fn devflow_release_files(&self, version: &str) -> Option<String> {
        Some(format!("{DEVFLOW_REPOSITORY}/releases/download/v{version}"))
    }
}

/// The workflow that builds the packages of a release on GitHub.
const WORKFLOW_PATH: &str = ".github/workflows/release.yml";
const WORKFLOW_TEXT: &str = include_str!("github/release.yml");
/// The IDs of the texts that released versions of devflow wrote: 0.3.0. Whoever changes the
/// workflow after a release adds the ID of the text of that release.
const OLDER_WORKFLOWS: [&str; 1] = ["ec9a9e72e080d8fdaecf3359d923049ef6ad213c"];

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

    /// A `gh` that answers the looks at a run one after the other, and counts the pauses.
    fn looks(
        answers: &[&str],
    ) -> (
        impl Fn(&[&str]) -> Result<String, String> + use<>,
        std::cell::Cell<u64>,
    ) {
        let queue = std::cell::RefCell::new(
            answers
                .iter()
                .map(|text| (*text).to_owned())
                .collect::<Vec<_>>(),
        );
        let ask = move |_: &[&str]| {
            let mut queue = queue.borrow_mut();
            Ok(match queue.len() {
                0 => String::new(),
                1 => queue[0].clone(),
                _ => queue.remove(0),
            })
        };
        (ask, std::cell::Cell::new(0))
    }

    #[test]
    fn e23_t02_c2_a_good_run_passes_and_a_failed_one_says_how_it_ended() {
        let (ask, paused) = looks(&["7 in_progress ", "7 completed success"]);
        let pause = |seconds: u64| paused.set(paused.get() + seconds);
        assert_eq!(wait_with(&ask, &pause, "v1.0.0", 7, 60), Ok(RunEnd::Passed));
        assert_eq!(
            paused.get(),
            LOOK_EVERY,
            "it waited once, between two looks"
        );
        let (ask, _) = looks(&["7 completed failure"]);
        assert_eq!(
            wait_with(&ask, &|_| {}, "v1.0.0", 7, 60),
            Ok(RunEnd::Failed("the run ended: failure".to_owned()))
        );
    }

    #[test]
    fn e23_t02_c2_no_run_and_a_run_that_does_not_end_are_told_apart() {
        let (ask, _) = looks(&["6 completed success"]);
        assert_eq!(wait_with(&ask, &|_| {}, "v1.0.0", 7, 25), Ok(RunEnd::NoRun));
        let (ask, paused) = looks(&["7 in_progress "]);
        let pause = |seconds: u64| paused.set(paused.get() + seconds);
        assert_eq!(
            wait_with(&ask, &pause, "v1.0.0", 7, 25),
            Ok(RunEnd::Unfinished)
        );
        assert_eq!(paused.get(), 25, "it waited the whole time and no longer");
        let broken = |_: &[&str]| Err("no answer".to_owned());
        assert_eq!(
            wait_with(&broken, &|_| {}, "v1.0.0", 7, 0),
            Err("no answer".to_owned())
        );
    }

    #[test]
    fn e25_t05_c3_the_run_that_was_started_is_the_one_newer_than_all_before() {
        // The looks before the start, the start itself, and the looks until the run shows up.
        let old = "7 completed failure\n5 completed success";
        let new = "9 queued \n7 completed failure\n5 completed success";
        let (ask, paused) = looks(&[old, "", old, new]);
        let pause = |seconds: u64| paused.set(paused.get() + seconds);
        assert_eq!(start_with(&ask, &pause, "v1.0.0", 60), Ok(Some(9)));
        assert_eq!(paused.get(), LOOK_EVERY);
        // It never takes an older one for it.
        let (ask, _) = looks(&[old]);
        assert_eq!(start_with(&ask, &|_| {}, "v1.0.0", 20), Ok(None));
        let (ask, _) = looks(&["", "", "3 queued "]);
        assert_eq!(start_with(&ask, &|_| {}, "v1.0.0", 0), Ok(Some(3)));
        // Of several runs the one that is asked for counts.
        let (ask, _) = looks(&[old]);
        assert_eq!(wait_with(&ask, &|_| {}, "v1.0.0", 5, 0), Ok(RunEnd::Passed));
        let (ask, _) = looks(&["what"]);
        assert!(start_with(&ask, &|_| {}, "v1.0.0", 0).is_err());
    }

    #[test]
    fn e25_t05_c1_only_a_start_by_hand_or_by_the_ship_starts_the_workflow() {
        let events = WORKFLOW_TEXT.split("\non:\n").nth(1).unwrap_or_default();
        let events: Vec<&str> = events
            .lines()
            .take_while(|line| line.is_empty() || line.starts_with(' '))
            .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
            .collect();
        assert_eq!(events, ["  workflow_dispatch:"]);
        assert!(!WORKFLOW_TEXT.contains("github.ref_name"));
    }

    #[test]
    fn e23_t02_c2_the_files_of_a_release_are_listed_and_a_release_that_is_not_there_is_none() {
        let two = |_: &[&str]| Ok("a.tar.gz\na.tar.gz.sha256\n".to_owned());
        assert_eq!(
            files_with(&two, "v1"),
            Ok(Some(vec![
                "a.tar.gz".to_owned(),
                "a.tar.gz.sha256".to_owned()
            ]))
        );
        let none = |_: &[&str]| Err("release not found".to_owned());
        assert_eq!(files_with(&none, "v1"), Ok(None));
        let empty = |_: &[&str]| Ok(String::new());
        assert_eq!(files_with(&empty, "v1"), Ok(Some(Vec::new())));
        let down = |_: &[&str]| Err("HTTP 502".to_owned());
        assert_eq!(files_with(&down, "v1"), Err("HTTP 502".to_owned()));
    }

    #[test]
    fn e23_t03_c2_the_workflow_builds_each_target_and_attaches_the_package_under_its_name() {
        let text = WORKFLOW_TEXT;
        for part in [
            "workflow_dispatch:",
            "inputs:",
            "actions/checkout",
            "runs-on: ${{ matrix.runner }}",
            ".devflow/config.yml",
            "shasum -a 256",
            "gh release upload",
            "${name}-${version}-${TARGET}.tar.gz",
        ] {
            assert!(text.contains(part), "{part}");
        }
        for target in crate::formats::config::TARGETS {
            assert!(text.contains(&format!("target: {target}")), "{target}");
        }
        let host = GitHub.host_files();
        assert_eq!(host.len(), 1);
        assert_eq!(host[0].path, ".github/workflows/release.yml");
    }

    #[test]
    fn e23_t03_c3_this_repository_holds_the_workflow_that_the_adapter_writes() {
        let own = include_str!("../../.github/workflows/release.yml");
        assert_eq!(own, WORKFLOW_TEXT);
    }
}
