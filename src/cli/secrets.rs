//! `devflow secrets`: finds secrets before they get into git.

use std::path::Path;

use crate::adapters::git::{GitError, Repository};
use crate::core::secrets;

/// `scan`: gives the reason why the staged content must not be committed.
pub fn scan(dir: &Path) -> Result<Vec<String>, GitError> {
    Ok(staged(&Repository::find(dir)?)?.into_iter().collect())
}

/// What was found in the staged content, without showing it in full.
pub fn staged(repository: &Repository) -> Result<Option<String>, GitError> {
    let mut findings = Vec::new();
    repository.each_staged(|file, content| findings.extend(secrets::scan(file, content)))?;
    if findings.is_empty() {
        return Ok(None);
    }
    let mut text = "the staged content looks like it holds secrets. Take them out and stage the \
         files again; replace every one that was pushed or shared before:"
        .to_owned();
    for finding in findings {
        text += &format!("\n  {finding}");
    }
    Ok(Some(text))
}
