//! The host of a project that names no tracker: nothing is carried anywhere, so every operation
//! of the contract that needs a host says so (decision record 0010).
use std::path::{Path, PathBuf};

use crate::adapters::forges;
use crate::core::connection::{Connection, Local};
use crate::core::forge::{self, CodeHost, Forge, PullRequest};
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

    fn pull_request_base(&self, _: &Path, _: u64) -> Result<String, String> {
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
