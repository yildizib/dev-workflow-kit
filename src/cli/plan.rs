//! `devflow plan`: the releases and epics of the project.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{Answer, Approved, DocumentError, document, finish, with_place};
use super::show::table;
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{DECISIONS, GUIDE, PLAN, PRODUCT, SESSION, STANDARDS};
use crate::core::{plan, standards};
use crate::formats::guide::{self, Reference};
use crate::formats::plan::FRAME;
use crate::formats::{approval, product};

/// Writes the first plan. The product comes before it.
pub fn new(dir: &Path) -> Answer {
    let root = Repository::find(dir)?.root;
    let is_product_approved = project_files::text(&root, PRODUCT)?.is_some_and(|text| {
        product::mistakes(&text).is_empty() && matches!(approval::read(&text), Ok(Some(_)))
    });
    if !is_product_approved {
        return Ok(Err(format!(
            "the developer has not approved a complete {PRODUCT} yet, and nothing is planned before \
             that. `devflow product check` shows what is missing."
        )));
    }
    if !project_files::create(&root, PLAN, FRAME)? {
        return Ok(Err(format!(
            "{PLAN} exists already and stays as it is. `devflow plan show` shows it."
        )));
    }
    Ok(Ok(format!(
        "Written: {PLAN}\n\nNext step: take the decisions that are expensive to reverse, each as a \
         record in {DECISIONS}/, then write {STANDARDS}, the project part of {GUIDE}, and the \
         releases and epics. `devflow plan check` shows what is missing.\n"
    )))
}

/// Shows the releases with their epics.
pub fn show(dir: &Path) -> Answer {
    let root = Repository::find(dir)?.root;
    let Some(plan) = project_files::plan(&root)? else {
        return Ok(Err(format!(
            "{PLAN} does not exist yet. `devflow plan new` writes it."
        )));
    };
    let text = project_files::text(&root, PLAN)?.unwrap_or_default();
    let mut shown = match approval::read(&text) {
        Ok(Some(date)) => format!("The developer approved this plan on {date}.\n"),
        _ => "This plan is a draft: the developer has not approved it yet.\n".to_owned(),
    };
    for release in &plan.releases {
        shown += &format!("\nRelease {}: {}\n", release.version, release.title);
        let rows = release.epics.iter().map(|epic| {
            let after: Vec<_> = epic.depends.iter().map(ToString::to_string).collect();
            let after = match after.is_empty() {
                true => String::new(),
                false => format!("after {}", after.join(", ")),
            };
            let name = format!("{} {}", epic.id, epic.name);
            [name, epic.status.to_string(), after]
        });
        shown += &table(&rows.collect::<Vec<_>>());
    }
    Ok(Ok(shown))
}

const APPROVED: Approved = Approved {
    file: PLAN,
    start: "devflow plan new",
    check: "devflow plan check",
    next: "commit it on a docs/ branch and open a pull request into develop.",
};

/// Reports every mistake in one run: in the plan and in the documents it stands on. With
/// `is_approved`, a plan without one is recorded as approved by the developer.
pub fn check(dir: &Path, is_approved: bool, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let root = Repository::find(dir)?.root;
    let passed = check_documents(&root, out)?;
    if !passed {
        return finish(out, passed, "devflow plan check");
    }
    APPROVED.go_on(&root, out, is_approved)
}

/// The same for the files below `root`. Gives whether nothing is wrong.
pub fn check_documents(root: &Path, out: &mut dyn Write) -> Result<bool, DocumentError> {
    let mut passed = document(root, out, "plan", PLAN, |text| {
        let mut mistakes = plan::mistakes(text);
        // In front, so that it is seen: without a status nobody knows whether the plan counts.
        mistakes.splice(..0, approval::read(text).err());
        Ok(with_place(PLAN, mistakes))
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
