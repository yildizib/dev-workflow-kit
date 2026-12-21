//! `devflow sync`: what is carried to the trackers, and what waits.

use std::path::Path;

use super::documents::Answer;
use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};

/// Says whether GitHub is connected. It changes nothing, here or there.
pub fn status(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let connection = github::connection(&repository, &config)?;
    Ok(Ok(format!("{connection}\n")))
}
