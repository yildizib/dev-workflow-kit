//! Finds out whether the work of a branch is merged, and deletes branches.

use std::path::Path;

use super::{GitError, Repository, answer};

impl Repository {
    /// Whether `target`, a commit of `branch`, has the work of `commit`: the commit itself, or one
    /// commit made of all of them, which has the same content.
    pub fn is_merged(&self, commit: &str, branch: &str, target: &str) -> Result<bool, GitError> {
        if self.is_before(commit, target)? {
            return Ok(true);
        }
        let Some(common) = self.common_commit(commit, branch)? else {
            return Ok(false);
        };
        let contents = self.log("%T", &common, target)?;
        Ok(contents.contains(&self.content(commit)?))
    }

    /// Whether git keeps `path` or something below it.
    pub fn is_tracked(&self, path: &Path) -> Result<bool, GitError> {
        let path = format!(":(top,literal){}", path.display());
        Ok(!answer(&self.root, &["ls-files", "--", &path])?.is_empty())
    }

    /// Where the remote has the branch now. This asks the remote itself.
    pub fn remote_commit(&self, remote: &str, branch: &str) -> Result<Option<String>, GitError> {
        let name = format!("refs/heads/{branch}");
        let found = answer(&self.root, &["ls-remote", remote, &name])?;
        let found = String::from_utf8_lossy(&found);
        Ok(found.split_whitespace().next().map(ToOwned::to_owned))
    }

    /// How many commits of `branch` the remote does not have, as far as the last push or fetch
    /// tells; `None` when it knows no such branch. This asks nobody.
    pub fn commits_ahead(&self, remote: &str, branch: &str) -> Result<Option<usize>, GitError> {
        let known = format!("refs/remotes/{remote}/{branch}");
        if self.commit_of(&known)?.is_none() {
            return Ok(None);
        }
        let range = format!("{known}..refs/heads/{branch}");
        let count = answer(&self.root, &["rev-list", "--count", &range])?;
        Ok(String::from_utf8_lossy(&count).trim().parse().ok())
    }

    /// Pushes `branch` to the remote under the same name. The hooks of the project run.
    pub fn push_branch(&self, remote: &str, branch: &str) -> Result<(), GitError> {
        let name = format!("refs/heads/{branch}:refs/heads/{branch}");
        answer(&self.root, &["push", "--quiet", remote, &name]).map(drop)
    }

    /// Brings the commits of `branch` on the remote here, without touching any branch, and gives
    /// the one it stands at.
    pub fn fetch_branch(&self, remote: &str, branch: &str) -> Result<String, GitError> {
        let name = format!("refs/heads/{branch}");
        answer(&self.root, &["fetch", "--quiet", remote, &name])?;
        let commit = answer(
            &self.root,
            &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        )?;
        Ok(String::from_utf8_lossy(&commit).trim().to_owned())
    }

    /// Sets the tag `name` on `commit`; the tag must not exist yet.
    pub fn create_tag(&self, name: &str, commit: &str) -> Result<(), GitError> {
        answer(&self.root, &["tag", "--no-sign", "--", name, commit]).map(drop)
    }

    /// Sends the tag `name` to the remote.
    pub fn push_tag(&self, remote: &str, name: &str) -> Result<(), GitError> {
        let tag = format!("refs/tags/{name}:refs/tags/{name}");
        answer(&self.root, &["push", "--quiet", remote, &tag]).map(drop)
    }

    /// Deletes the branch on the remote, but only while it is at `commit`.
    pub fn delete_remote_branch(
        &self,
        remote: &str,
        branch: &str,
        commit: &str,
    ) -> Result<(), GitError> {
        let lease = format!("--force-with-lease=refs/heads/{branch}:{commit}");
        let delete = format!(":refs/heads/{branch}");
        answer(&self.root, &["push", "--quiet", &lease, remote, &delete]).map(drop)
    }

    /// Forgets a branch that the remote does not have any more.
    pub fn forget_remote_branch(&self, remote: &str, branch: &str) -> Result<(), GitError> {
        let name = format!("refs/remotes/{remote}/{branch}");
        answer(&self.root, &["update-ref", "-d", &name]).map(drop)
    }

    /// Deletes a branch here. git refuses when a working copy has it checked out.
    pub fn delete_branch(&self, branch: &str) -> Result<(), GitError> {
        answer(&self.root, &["branch", "--quiet", "-D", "--", branch]).map(drop)
    }
}
