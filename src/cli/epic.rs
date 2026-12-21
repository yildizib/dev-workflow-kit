//! `devflow epic`: the epic that is open.

mod start;

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{DocumentError, document, finish, with_place};
use super::show::report;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::kit::PLAN;
use crate::core::{epic, tasks};
use crate::formats;

pub use start::{approve, start};

/// Reports every mistake in the documents of the open epic in one run.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let root = Repository::find(dir)?.root;
    let passed = check_open(&root, out)?;
    finish(out, passed, "devflow epic check")
}

/// The same for the files below `root`. Gives whether nothing is wrong.
fn check_open(root: &Path, out: &mut dyn Write) -> Result<bool, DocumentError> {
    let plan = project_files::plan(root)?;
    let open: Vec<_> = plan.iter().flat_map(epic::open).collect();
    if open.is_empty() {
        writeln!(out, "No epic is open in {PLAN}: there is nothing to check.")?;
    }
    let mut passed = true;
    for epic in open {
        let (id, title) = (epic.id, format!("{} {}", epic.id, epic.name));
        let folder = project_files::epic_folder(epic);
        let misnamed = project_files::misnamed_folders(root, epic)?;
        if !misnamed.is_empty() {
            let wrong = misnamed.iter().map(|other| {
                format!("{other}: {PLAN} names this epic '{title}'; expected {folder}")
            });
            passed &= report(out, &format!("{id} folder"), &wrong.collect::<Vec<_>>())?;
        }
        let file = format!("{folder}/epic.md");
        passed &= document(root, out, &format!("{id} epic.md"), &file, |text| {
            Ok(with_place(&file, formats::epic::mistakes(&title, text)))
        })?;
        let file = project_files::tasks_file(epic);
        passed &= document(root, out, &format!("{id} tasks.md"), &file, |text| {
            Ok(with_place(&file, tasks::mistakes(id, text)))
        })?;
    }
    Ok(passed)
}
