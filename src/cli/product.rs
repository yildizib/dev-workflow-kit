//! `devflow product`: what the product is, for whom, and what is out.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{Approved, DocumentError, document, finish, with_place};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::kit::PRODUCT;
use crate::formats::product;

/// Writes the file with its questions.
pub fn start(dir: &Path, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let root = Repository::find(dir)?.root;
    let is_new = project_files::create(&root, PRODUCT, &product::frame())?;
    if is_new {
        writeln!(
            out,
            "Written: {PRODUCT}\n\nNext step: ask the developer its questions, one at a time, and \
             write each answer below its question. `devflow product check` shows what is missing."
        )?;
    } else {
        writeln!(
            out,
            "{PRODUCT} exists already and stays as it is. `devflow product check` shows what is \
             missing in it."
        )?;
    }
    out.flush()?;
    Ok(if is_new { Exit::Passed } else { Exit::Refused })
}

/// Reports every part that is empty. With `is_approved`, a complete file is recorded as
/// approved by the developer.
pub fn check(dir: &Path, is_approved: bool, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let root = Repository::find(dir)?.root;
    let passed = document(&root, out, "product", PRODUCT, |text| {
        Ok(with_place(PRODUCT, product::mistakes(text)))
    })?;
    if !passed {
        return finish(out, passed, "devflow product check");
    }
    APPROVED.go_on(&root, out, is_approved)
}

const APPROVED: Approved = Approved {
    file: PRODUCT,
    start: "devflow product start",
    check: "devflow product check",
    next: "commit it on a docs/ branch. `devflow brainstorm new <topic>` opens a topic that is not \
           clear yet, and `devflow plan new` starts the plan.",
};
