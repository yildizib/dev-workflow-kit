//! `devflow status`: where the project stands. Changes nothing.

use std::path::Path;

use crate::adapters::git::{GitError, Repository};

/// The text for the project that `dir` belongs to.
pub fn text(dir: &Path) -> Result<String, GitError> {
    let repository = Repository::find(dir)?;
    let branch = repository
        .branch
        .as_deref()
        .unwrap_or("none (detached HEAD)");
    Ok(format!(
        "Repository: {}\nBranch: {branch}\n",
        repository.root.display()
    ))
}
