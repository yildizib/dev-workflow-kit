//! The host of a project that names no tracker: nothing is carried anywhere, so every operation
//! of the contract that needs a host says so (decision record 0010).
use std::path::{Path, PathBuf};

use crate::adapters::forges;
use crate::core::connection::{Connection, Local};
use crate::core::forge::{self, CodeHost, Forge, PullEnds, PullRequest};
use crate::core::sync::{Issue, Pull};

/// What every operation answers: there is no host to do it.
const NO_HOST: &str = "this project names no tracker, so there is no host to ask";

pub struct LocalOnly;

impl forge::Tracker for LocalOnly {
    fn create_issue(&self, _: &Path, _: &str, _: &str) -> Result<u64, String> {
        Err(NO_HOST.to_owned())
    }

    fn close_issue(&self, _: &Path, _: u64, _: &str) -> Result<(), String> {
        Err(NO_HOST.to_owned())
    }

    fn close_issue_not_planned(&self, _: &Path, _: u64, _: &str) -> Result<(), String> {
        Err(NO_HOST.to_owned())
    }

    fn issue_state(&self, _: &Path, _: u64) -> Result<Issue, String> {
        Err(NO_HOST.to_owned())
    }
}

impl CodeHost for LocalOnly {
    fn find_pull_request(
        &self,
        _: &Path,
        _: &str,
        _: Option<&str>,
    ) -> Result<Option<PullRequest>, String> {
        Err(NO_HOST.to_owned())
    }

    fn create_pull_request(
        &self,
        _: &Path,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<u64, String> {
        Err(NO_HOST.to_owned())
    }

    fn squash_pull_request(
        &self,
        _: &Path,
        _: u64,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), String> {
        Err(NO_HOST.to_owned())
    }

    fn merge_pull_request(
        &self,
        _: &Path,
        _: u64,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), String> {
        Err(NO_HOST.to_owned())
    }

    fn pull_state(&self, _: &Path, _: u64) -> Result<Pull, String> {
        Err(NO_HOST.to_owned())
    }

    fn pull_request_ends(&self, _: &Path, _: u64) -> Result<PullEnds, String> {
        Err(NO_HOST.to_owned())
    }

    fn create_release(
        &self,
        _: &Path,
        _: &str,
        _: &str,
        _: &Path,
        _: &[PathBuf],
    ) -> Result<(), String> {
        Err(NO_HOST.to_owned())
    }
}

impl Forge for LocalOnly {
    fn name(&self) -> &'static str {
        "local"
    }

    fn shown_name(&self) -> &'static str {
        "this machine"
    }

    fn connection(&self, _: &Path, _: bool) -> Connection {
        Connection::Local(Local::NoTracker(forges::how_to_connect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::forge::NO_RUNS;

    #[test]
    fn e22_t03_c1_the_local_adapter_answers_local_and_does_nothing_on_a_host() {
        let dir = Path::new("/nonexistent");
        let host = LocalOnly;
        for has_remote in [false, true] {
            assert_eq!(
                host.connection(dir, has_remote),
                Connection::Local(Local::NoTracker(
                    "`trackers: github` to connect GitHub".to_owned()
                ))
            );
        }
        assert_eq!((host.name(), host.shown_name()), ("local", "this machine"));
        let refused = Err(NO_HOST.to_owned());
        assert_eq!(forge::Tracker::create_issue(&host, dir, "t", "b"), refused);
        assert_eq!(
            forge::Tracker::close_issue(&host, dir, 1, "c"),
            Err(NO_HOST.to_owned())
        );
        assert_eq!(
            forge::Tracker::issue_state(&host, dir, 1),
            Err(NO_HOST.to_owned())
        );
        assert_eq!(
            host.find_pull_request(dir, "b", None),
            Err(NO_HOST.to_owned())
        );
        assert_eq!(host.create_pull_request(dir, "d", "b", "t", "x"), refused);
        assert_eq!(
            host.squash_pull_request(dir, 1, "c", "s", "b"),
            Err(NO_HOST.to_owned())
        );
        assert_eq!(
            host.merge_pull_request(dir, 1, "c", "s", "b"),
            Err(NO_HOST.to_owned())
        );
        assert_eq!(host.pull_state(dir, 1), Err(NO_HOST.to_owned()));
        assert_eq!(host.pull_request_ends(dir, 1), Err(NO_HOST.to_owned()));
        assert_eq!(
            host.create_release(dir, "v1", "t", Path::new("n.md"), &[]),
            Err(NO_HOST.to_owned())
        );
        // The runs are the default of the contract: a host that builds nothing refuses them.
        assert_eq!(host.start_run(dir, "v1", 0), Err(NO_RUNS.to_owned()));
        assert_eq!(host.wait_for_run(dir, "v1", 7, 0), Err(NO_RUNS.to_owned()));
        assert_eq!(host.release_files(dir, "v1"), Err(NO_RUNS.to_owned()));
    }
}
