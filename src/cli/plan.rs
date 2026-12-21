//! `devflow plan`: the releases and epics of the project.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{DocumentError, document, finish, with_place};
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{GUIDE, PLAN, SESSION, STANDARDS};
use crate::core::{plan, standards};
use crate::formats::guide::{self, Reference};

/// Reports every mistake in one run: in the plan and in the documents it stands on.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let root = Repository::find(dir)?.root;
    let passed = check_documents(&root, out)?;
    finish(out, passed, "devflow plan check")
}

/// The same for the files below `root`. Gives whether nothing is wrong.
pub fn check_documents(root: &Path, out: &mut dyn Write) -> Result<bool, DocumentError> {
    let mut passed = document(root, out, "plan", PLAN, |text| {
        Ok(with_place(PLAN, plan::mistakes(text)))
    })?;
    passed &= document(root, out, "standards", STANDARDS, |text| {
        let records = project_files::records(root)?;
        Ok(with_place(STANDARDS, standards::mistakes(text, &records)))
    })?;
    passed &= document(root, out, "references", GUIDE, |_| broken_references(root))?;
    Ok(passed)
}

/// What the agent guide points to and what does not exist.
pub fn broken_references(root: &Path) -> Result<Vec<String>, FileError> {
    let text = project_files::text(root, GUIDE)?.unwrap_or_default();
    let mut problems = Vec::new();
    for Reference { line, path } in guide::references(&text) {
        if path != SESSION && !project_files::exists(root, &path)? {
            problems.push(format!("{GUIDE}:{line}: {path} does not exist"));
        }
    }
    Ok(problems)
}
