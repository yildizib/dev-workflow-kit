//! What a code host and an issue tracker give devflow (decision record 0010). The core and the
//! commands know a host only through this contract, so a host that fills it is added without a
//! change of a rule. No process: whatever starts a program or reads a file is the business of the
//! adapter.
use std::path::{Path, PathBuf};

use super::connection::Connection;
use super::rights::Right;
use super::sync::{Issue, Pull};

/// What a host knows of the pull request of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    pub number: u64,
    pub state: State,
    /// The commit that the merge made on the target branch.
    pub merge_commit: Option<String>,
}

/// The two branches of a pull request, by their names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullEnds {
    /// The branch that it merges into.
    pub base: String,
    /// The branch that it comes from.
    pub head: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Open,
    Merged,
    Closed,
}

/// Every operation of the contract, by name: the tracker, the code host and the connection. An
/// adapter that fills the contract gives each of them, and a test keeps its functions and this
/// list together.
pub const OPERATIONS: [&str; 16] = [
    "connection",
    "create_issue",
    "close_issue",
    "close_issue_not_planned",
    "issue_state",
    "find_pull_request",
    "create_pull_request",
    "squash_pull_request",
    "merge_pull_request",
    "pull_state",
    "pull_request_ends",
    "create_release",
    "add_release_files",
    "start_run",
    "wait_for_run",
    "release_files",
];

/// How a plan names an issue of a host: the name of the host, `#` and the number.
pub fn reference(host: &str, number: u64) -> String {
    format!("{host}#{number}")
}

/// The number in a reference of this host; `None` for an empty one or one of another host.
pub fn issue_number(host: &str, reference: &str) -> Option<u64> {
    reference
        .strip_prefix(host)?
        .strip_prefix('#')?
        .trim()
        .parse()
        .ok()
}

/// The issues of a project. A tracker needs no code host, so a host such as Jira fills this part
/// alone. The error is what the tracker said, in one line.
pub trait Tracker {
    /// Opens an issue and gives its number.
    fn create_issue(&self, dir: &Path, title: &str, body: &str) -> Result<u64, String>;

    /// Closes an issue as done, with a comment.
    fn close_issue(&self, dir: &Path, number: u64, comment: &str) -> Result<(), String>;

    /// Closes an issue as not planned, with a comment.
    fn close_issue_not_planned(&self, dir: &Path, number: u64, comment: &str)
    -> Result<(), String>;

    fn issue_state(&self, dir: &Path, number: u64) -> Result<Issue, String>;
}

/// The pull requests and the releases of a project. The error is what the host said, in one line.
pub trait CodeHost {
    /// The newest pull request that has `branch` as its head, among those that go into `base`
    /// when it is given; `None` when it has none.
    fn find_pull_request(
        &self,
        dir: &Path,
        branch: &str,
        base: Option<&str>,
    ) -> Result<Option<PullRequest>, String>;

    /// Opens a pull request and gives its number.
    fn create_pull_request(
        &self,
        dir: &Path,
        base: &str,
        head: &str,
        title: &str,
        body: &str,
    ) -> Result<u64, String>;

    /// Merges the pull request as one commit, only while its head is still `head_commit`.
    fn squash_pull_request(
        &self,
        dir: &Path,
        number: u64,
        head_commit: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String>;

    /// Merges the pull request with a merge commit, only while its head is still `head_commit`.
    fn merge_pull_request(
        &self,
        dir: &Path,
        number: u64,
        head_commit: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String>;

    fn pull_state(&self, dir: &Path, number: u64) -> Result<Pull, String>;

    /// The branch that a pull request merges into and the branch that it comes from.
    fn pull_request_ends(&self, dir: &Path, number: u64) -> Result<PullEnds, String>;

    /// Publishes the release of an existing tag with its notes and the files that go with it.
    fn create_release(
        &self,
        dir: &Path,
        tag: &str,
        title: &str,
        notes_file: &Path,
        assets: &[PathBuf],
    ) -> Result<(), String>;

    /// Adds files to the release of `tag`; one with the same name is replaced.
    fn add_release_files(
        &self,
        _dir: &Path,
        _tag: &str,
        _assets: &[PathBuf],
    ) -> Result<(), String> {
        Err("this host cannot add files to a release that it has".to_owned())
    }

    /// Starts the run that builds the release of `tag` and looks up to `seconds` for it. Gives the
    /// number of the run that it started, never of an older one; `None` when it did not show up.
    /// A host that builds nothing does not have to fill the operations of a run.
    fn start_run(&self, _dir: &Path, _tag: &str, _seconds: u64) -> Result<Option<u64>, String> {
        Err(NO_RUNS.to_owned())
    }

    /// Waits up to `seconds` for the run `run` of `tag` to end.
    fn wait_for_run(
        &self,
        _dir: &Path,
        _tag: &str,
        _run: u64,
        _seconds: u64,
    ) -> Result<RunEnd, String> {
        Err(NO_RUNS.to_owned())
    }

    /// The names of the files that the release of `tag` holds, or `None` when it has no release.
    fn release_files(&self, _dir: &Path, _tag: &str) -> Result<Option<Vec<String>>, String> {
        Err(NO_RUNS.to_owned())
    }
}

/// How the run of a host that builds a release ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunEnd {
    Passed,
    /// It ended without success; the text says how.
    Failed(String),
    /// It was seen and had not ended when the time was over. Waiting longer can end it.
    Unfinished,
    /// The host does not list the run (any more).
    NoRun,
}

/// What a host that has no runs answers.
pub const NO_RUNS: &str = "this host has no runs that build a release";

/// A file that a host needs in the project, such as the workflow that builds its releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostFile {
    /// From the root of the project.
    pub path: &'static str,
    pub text: &'static str,
    /// The IDs that git gives to the texts of the released versions of devflow before this one.
    /// A file that still is one of them was not changed by the project and can be renewed.
    pub older: &'static [&'static str],
}

/// What one command of the program of a host does, for the rules of the steps of an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// It only reads: no right, no proof.
    Reads,
    /// It writes on the host and needs this right. `proof` says whether the proof of the task
    /// comes first.
    Writes { right: Right, proof: bool },
    /// It merges a pull request: it needs the right and the proof, and it is the developer's when
    /// the pull request goes into one of `permanent` or into a branch that is not known. `said`
    /// is what the developer is told about it.
    Merges {
        right: Right,
        permanent: &'static [&'static str],
        said: &'static str,
    },
    /// Only the developer does it.
    Developer(&'static str),
    /// It can write anything, so nothing can be said about it. The text says why.
    Anything(&'static str),
    /// The command has no kind of step yet.
    Unknown,
}

/// The program of a host that an agent runs, and what its commands do. The rules of the steps ask
/// it, so they name no program of a host.
pub trait HostProgram {
    /// The name of the program, as it is typed.
    fn program(&self) -> &'static str;

    /// What the command `<program> <group> <action>` does. `action` is the first word after the
    /// group that is no option.
    fn effect(&self, group: &str, action: Option<&str>) -> Effect;
}

/// A host of a project: its tracker, its code host, and whether it can be reached now.
pub trait Forge: Tracker + CodeHost {
    /// The name that `trackers:` in `.devflow/config.yml` and a reference in a plan give it.
    fn name(&self) -> &'static str;

    /// The name that devflow shows to the developer.
    fn shown_name(&self) -> &'static str;

    /// Whether the host can be reached now. `has_remote` tells whether the project has a remote.
    /// Nothing is asked of the host when the answer is already known.
    fn connection(&self, dir: &Path, has_remote: bool) -> Connection;

    /// The program that an agent runs to reach the host, when it has one.
    fn host_program(&self) -> Option<&dyn HostProgram> {
        None
    }

    /// The files that the host needs in a project that names it. The default is none.
    fn host_files(&self) -> Vec<HostFile> {
        Vec::new()
    }

    /// The address that leads to the newest release of devflow itself, when this host holds the
    /// releases of devflow.
    fn newest_devflow_release(&self) -> Option<String> {
        None
    }

    /// The address of the folder with the files of release `version` of devflow itself.
    fn devflow_release_files(&self, _version: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::core::connection::{Local, Reached};

    /// A host that is none of the real ones: it writes down what it was asked.
    #[derive(Default)]
    struct Fake {
        asked: RefCell<Vec<String>>,
    }

    impl Fake {
        fn note(&self, what: &str) {
            self.asked.borrow_mut().push(what.to_owned());
        }
    }

    impl Tracker for Fake {
        fn create_issue(&self, _: &Path, title: &str, _: &str) -> Result<u64, String> {
            self.note(&format!("create_issue {title}"));
            Ok(7)
        }
        fn close_issue(&self, _: &Path, number: u64, _: &str) -> Result<(), String> {
            self.note(&format!("close_issue {number}"));
            Ok(())
        }
        fn close_issue_not_planned(&self, _: &Path, number: u64, _: &str) -> Result<(), String> {
            self.note(&format!("close_issue_not_planned {number}"));
            Ok(())
        }
        fn issue_state(&self, _: &Path, number: u64) -> Result<Issue, String> {
            self.note(&format!("issue_state {number}"));
            Ok(Issue::Closed)
        }
    }

    impl CodeHost for Fake {
        fn find_pull_request(
            &self,
            _: &Path,
            branch: &str,
            base: Option<&str>,
        ) -> Result<Option<PullRequest>, String> {
            self.note(&format!("find_pull_request {branch} {base:?}"));
            Ok(Some(PullRequest {
                number: 3,
                state: State::Merged,
                merge_commit: Some("abc".to_owned()),
            }))
        }
        fn create_pull_request(
            &self,
            _: &Path,
            base: &str,
            head: &str,
            _: &str,
            _: &str,
        ) -> Result<u64, String> {
            self.note(&format!("create_pull_request {head} {base}"));
            Ok(3)
        }
        fn squash_pull_request(
            &self,
            _: &Path,
            number: u64,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<(), String> {
            self.note(&format!("squash_pull_request {number}"));
            Ok(())
        }
        fn merge_pull_request(
            &self,
            _: &Path,
            number: u64,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<(), String> {
            self.note(&format!("merge_pull_request {number}"));
            Ok(())
        }
        fn pull_state(&self, _: &Path, number: u64) -> Result<Pull, String> {
            self.note(&format!("pull_state {number}"));
            Ok(Pull::Merged)
        }
        fn pull_request_ends(&self, _: &Path, number: u64) -> Result<PullEnds, String> {
            self.note(&format!("pull_request_ends {number}"));
            Ok(PullEnds {
                base: "develop".to_owned(),
                head: "feature/x".to_owned(),
            })
        }
        fn create_release(
            &self,
            _: &Path,
            tag: &str,
            _: &str,
            _: &Path,
            _: &[PathBuf],
        ) -> Result<(), String> {
            self.note(&format!("create_release {tag}"));
            Ok(())
        }
        fn add_release_files(&self, _: &Path, tag: &str, _: &[PathBuf]) -> Result<(), String> {
            self.note(&format!("add_release_files {tag}"));
            Ok(())
        }
        fn start_run(&self, _: &Path, tag: &str, _: u64) -> Result<Option<u64>, String> {
            self.note(&format!("start_run {tag}"));
            Ok(Some(7))
        }
        fn wait_for_run(&self, _: &Path, tag: &str, _: u64, _: u64) -> Result<RunEnd, String> {
            self.note(&format!("wait_for_run {tag}"));
            Ok(RunEnd::Passed)
        }
        fn release_files(&self, _: &Path, tag: &str) -> Result<Option<Vec<String>>, String> {
            self.note(&format!("release_files {tag}"));
            Ok(Some(vec!["a.tar.gz".to_owned()]))
        }
    }

    impl Forge for Fake {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn shown_name(&self) -> &'static str {
            "Fake Host"
        }
        fn connection(&self, _: &Path, has_remote: bool) -> Connection {
            match has_remote {
                true => Connection::Connected(Reached {
                    host: "Fake Host".to_owned(),
                    repository: "owner/name".to_owned(),
                }),
                false => Connection::Local(Local::NoRemote),
            }
        }
    }

    #[test]
    fn e22_t01_c1_a_host_that_is_none_of_the_real_ones_fills_the_contract() {
        let fake = Fake::default();
        let host: &dyn Forge = &fake;
        let dir = Path::new(".");
        assert_eq!(host.create_issue(dir, "a task", "body"), Ok(7));
        assert_eq!(host.close_issue(dir, 7, "done"), Ok(()));
        assert_eq!(host.close_issue_not_planned(dir, 7, "no"), Ok(()));
        assert_eq!(host.issue_state(dir, 7), Ok(Issue::Closed));
        let found = host.find_pull_request(dir, "feature/x", Some("develop"));
        assert_eq!(found.map(|pull| pull.map(|pull| pull.number)), Ok(Some(3)));
        assert_eq!(
            host.create_pull_request(dir, "develop", "feature/x", "t", "b"),
            Ok(3)
        );
        assert_eq!(host.squash_pull_request(dir, 3, "abc", "s", "b"), Ok(()));
        assert_eq!(host.merge_pull_request(dir, 3, "abc", "s", "b"), Ok(()));
        assert_eq!(host.pull_state(dir, 3), Ok(Pull::Merged));
        assert_eq!(
            host.pull_request_ends(dir, 3),
            Ok(PullEnds {
                base: "develop".to_owned(),
                head: "feature/x".to_owned()
            })
        );
        assert_eq!(
            host.create_release(dir, "v1.0.0", "t", Path::new("n.md"), &[]),
            Ok(())
        );
        assert_eq!(host.add_release_files(dir, "v1.0.0", &[]), Ok(()));
        assert_eq!(host.start_run(dir, "v1.0.0", 60), Ok(Some(7)));
        assert_eq!(host.wait_for_run(dir, "v1.0.0", 7, 60), Ok(RunEnd::Passed));
        assert_eq!(
            host.release_files(dir, "v1.0.0"),
            Ok(Some(vec!["a.tar.gz".to_owned()]))
        );
        assert_eq!(host.name(), "fake");
        assert_eq!(host.shown_name(), "Fake Host");
        assert_eq!(
            host.connection(dir, true),
            Connection::Connected(Reached {
                host: "Fake Host".to_owned(),
                repository: "owner/name".to_owned(),
            })
        );
        assert_eq!(
            host.connection(dir, false),
            Connection::Local(Local::NoRemote)
        );
        // Every operation of the contract was reachable through the trait object.
        let asked = fake.asked.borrow();
        for operation in OPERATIONS.iter().filter(|name| **name != "connection") {
            assert!(
                asked.iter().any(|line| line.starts_with(operation)),
                "{operation} was not asked: {asked:?}"
            );
        }
    }

    #[test]
    fn e22_t04_c1_a_reference_names_the_host_and_is_read_only_by_that_host() {
        assert_eq!(reference("github", 41), "github#41");
        assert_eq!(issue_number("github", "github#41"), Some(41));
        assert_eq!(issue_number("github", " github#41"), None);
        assert_eq!(issue_number("github", "gitlab#41"), None);
        assert_eq!(issue_number("github", ""), None);
        assert_eq!(issue_number("github", "github#x"), None);
        assert_eq!(issue_number("github", "github41"), None);
    }

    #[test]
    fn e23_t02_c1_the_runs_are_operations_that_a_host_without_runs_need_not_fill() {
        for operation in ["start_run", "wait_for_run", "release_files"] {
            assert!(OPERATIONS.contains(&operation), "{operation}");
        }
        /// A code host that fills only what the pull requests need.
        struct Bare;
        impl CodeHost for Bare {
            fn find_pull_request(
                &self,
                _: &Path,
                _: &str,
                _: Option<&str>,
            ) -> Result<Option<PullRequest>, String> {
                Ok(None)
            }
            fn create_pull_request(
                &self,
                _: &Path,
                _: &str,
                _: &str,
                _: &str,
                _: &str,
            ) -> Result<u64, String> {
                Ok(1)
            }
            fn squash_pull_request(
                &self,
                _: &Path,
                _: u64,
                _: &str,
                _: &str,
                _: &str,
            ) -> Result<(), String> {
                Ok(())
            }
            fn merge_pull_request(
                &self,
                _: &Path,
                _: u64,
                _: &str,
                _: &str,
                _: &str,
            ) -> Result<(), String> {
                Ok(())
            }
            fn pull_state(&self, _: &Path, _: u64) -> Result<Pull, String> {
                Ok(Pull::Open)
            }
            fn pull_request_ends(&self, _: &Path, _: u64) -> Result<PullEnds, String> {
                Ok(PullEnds {
                    base: "develop".to_owned(),
                    head: "feature/x".to_owned(),
                })
            }
            fn create_release(
                &self,
                _: &Path,
                _: &str,
                _: &str,
                _: &Path,
                _: &[PathBuf],
            ) -> Result<(), String> {
                Ok(())
            }
        }
        let dir = Path::new(".");
        assert_eq!(Bare.start_run(dir, "v1", 5), Err(NO_RUNS.to_owned()));
        assert_eq!(Bare.wait_for_run(dir, "v1", 7, 5), Err(NO_RUNS.to_owned()));
        assert_eq!(Bare.release_files(dir, "v1"), Err(NO_RUNS.to_owned()));
    }

    #[test]
    fn e22_t01_c1_the_tracker_alone_can_be_filled_without_a_code_host() {
        struct OnlyIssues;
        impl Tracker for OnlyIssues {
            fn create_issue(&self, _: &Path, _: &str, _: &str) -> Result<u64, String> {
                Ok(1)
            }
            fn close_issue(&self, _: &Path, _: u64, _: &str) -> Result<(), String> {
                Ok(())
            }
            fn close_issue_not_planned(&self, _: &Path, _: u64, _: &str) -> Result<(), String> {
                Ok(())
            }
            fn issue_state(&self, _: &Path, _: u64) -> Result<Issue, String> {
                Ok(Issue::Open)
            }
        }
        let tracker: &dyn Tracker = &OnlyIssues;
        assert_eq!(tracker.issue_state(Path::new("."), 1), Ok(Issue::Open));
    }
}
