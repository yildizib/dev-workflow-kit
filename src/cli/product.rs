//! `devflow product`: what the product is, for whom, and what is out.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{DocumentError, document, finish, with_place};
use crate::adapters::git::{self, Repository};
use crate::adapters::project_files;
use crate::core::kit::PRODUCT;
use crate::formats::{approval, date, product};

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
    let Some(text) = project_files::text(&root, PRODUCT)? else {
        writeln!(out, "\nNext step: `devflow product start` writes it.")?;
        out.flush()?;
        // What is not there cannot be approved.
        return Ok(if is_approved {
            Exit::Refused
        } else {
            Exit::Passed
        });
    };
    if is_approved {
        let today = date::day(git::local_time(&root)?);
        project_files::change(&root, PRODUCT, &approval::accept(&text, &today))?;
        writeln!(
            out,
            "\nRecorded in {PRODUCT}: approved by the developer on {today}.\n\nNext step: commit it \
             on a docs/ branch, and make the plan."
        )?;
    } else if let Ok(Some(date)) = approval::read(&text) {
        writeln!(
            out,
            "\nThe developer approved it on {date}. After a change of the product they approve it \
             again: `devflow product check --approved`."
        )?;
    } else {
        writeln!(
            out,
            "\nNext step: show it to the developer. When they approve it, record that with \
             `devflow product check --approved`."
        )?;
    }
    out.flush()?;
    Ok(Exit::Passed)
}
