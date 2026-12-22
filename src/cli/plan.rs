//! `devflow plan`: the releases and epics of the project.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{Answer, Approved, DocumentError, document, finish, today, with_place};
use super::show::{report, table};
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{DECISIONS, GUIDE, PLAN, PRODUCT, SESSION, STANDARDS, WORK};
use crate::core::{changes, plan, standards};
use crate::formats::guide::{self, Reference};
use crate::formats::plan::{FRAME, read_all};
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
        _ => "This plan is a draft: the developer has not approved it yet. `devflow plan check` \
              shows what is missing.\n"
            .to_owned(),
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
    let repository = Repository::find(dir)?;
    let approved = approved_plan(&repository, "HEAD")?;
    let root = repository.root;
    let passed = check_documents(&root, approved.as_deref(), out)?;
    if !passed {
        return finish(out, passed, "devflow plan check");
    }
    APPROVED.go_on(&root, out, is_approved)
}

/// The approved plan from which the work in `commit` started: the one of `develop`. `None` when
/// it is not there, or still a draft.
pub fn approved_plan(repository: &Repository, commit: &str) -> Result<Option<String>, GitError> {
    let Some(start) = repository.common_commit(commit, WORK)? else {
        return Ok(None);
    };
    let text = repository.file_in(&start, PLAN)?;
    Ok(text.filter(|text| matches!(approval::read(text), Ok(Some(_)))))
}

/// Shows what differs from the approved plan. With the `reason` for which the developer approved
/// it, the change is recorded.
pub fn change(dir: &Path, reason: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let Some(before) = approved_plan(&repository, "HEAD")? else {
        return Ok(Err(format!(
            "there is no approved plan on {WORK} yet, so a change needs no record. `devflow plan \
             check --approved` records the approval of the whole plan."
        )));
    };
    let root = repository.root;
    let Some(text) = project_files::text(&root, PLAN)? else {
        return Ok(Err(gone()));
    };
    if !plan::mistakes(&text).is_empty() || approval::read(&text).is_err() {
        return Ok(Err(format!(
            "{PLAN} has mistakes. `devflow plan check` names them; correct them first."
        )));
    }
    let changes = changes::between(&read_all(&before).0, &read_all(&text).0);
    if changes.is_empty() {
        return Ok(Ok(format!(
            "Nothing differs from the approved plan on {WORK}. Change {PLAN} first, and run this \
             command again.\n"
        )));
    }
    let mut shown = format!("Different from the approved plan on {WORK}:\n");
    for change in &changes {
        shown += &format!("\n{}\n", change.name);
        for detail in &change.details {
            shown += &format!("  {detail}\n");
        }
        if !change.needed_by.is_empty() {
            let waiting: Vec<_> = change.needed_by.iter().map(ToString::to_string).collect();
            shown += &format!("  needed by: {}\n", waiting.join(", "));
        }
    }
    let closed: Vec<_> = changes.iter().filter(|c| c.closed.is_some()).collect();
    if !closed.is_empty() {
        let names: Vec<_> = closed.iter().map(|change| &*change.name).collect();
        return Ok(Err(format!(
            "a completed or cancelled epic does not change any more: {}. Take the change back and \
             plan a new epic.\n\n{shown}",
            names.join(", ")
        )));
    }
    let open = changes::unrecorded(&before, &text, &changes);
    let Some(reason) = reason else {
        shown += match open.is_empty() {
            true => {
                "\nNothing is left to record. Next step: commit it on a docs/ branch and open a \
                     pull request into develop.\n"
            }
            false => {
                "\nNext step: show this to the developer. When they approve it, record it with \
                      `devflow plan change --approved <reason>`.\n"
            }
        };
        return Ok(Ok(shown));
    };
    if open.is_empty() {
        return Ok(Err(format!("nothing is left to record.\n\n{shown}")));
    }
    let recorded = changes::record(&text, &today(&root)?, &open, reason);
    project_files::change(&root, PLAN, &recorded)?;
    let names: Vec<_> = open.iter().map(|change| &*change.name).collect();
    shown += &format!(
        "\nRecorded in the change log of {PLAN}: {}.\n\nNext step: commit it on a docs/ branch and \
         open a pull request into develop.\n",
        names.join(", ")
    );
    Ok(Ok(shown))
}

/// The same for the files below `root`. `approved` is the plan from which the work started.
/// Gives whether nothing is wrong.
pub fn check_documents(
    root: &Path,
    approved: Option<&str>,
    out: &mut dyn Write,
) -> Result<bool, DocumentError> {
    let mut passed = if approved.is_some() && !project_files::exists(root, PLAN)? {
        report(out, "plan", &[gone()])?
    } else {
        document(root, out, "plan", PLAN, |text| {
            let mut mistakes = plan::mistakes(text);
            // In front, so that it is seen: without a status nobody knows whether the plan counts.
            mistakes.splice(..0, approval::read(text).err());
            // A line that is not understood would look like a change.
            if let Some(approved) = approved.filter(|_| mistakes.is_empty()) {
                mistakes = changes::mistakes(approved, text);
            }
            Ok(with_place(PLAN, mistakes))
        })?
    };
    passed &= document(root, out, "standards", STANDARDS, |text| {
        let records = project_files::records(root)?;
        Ok(with_place(STANDARDS, standards::mistakes(text, &records)))
    })?;
    passed &= document(root, out, "references", GUIDE, |_| broken_references(root))?;
    Ok(passed)
}

fn gone() -> String {
    format!(
        "{PLAN} is gone, and the developer has approved it on {WORK}. Bring it back from there."
    )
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
