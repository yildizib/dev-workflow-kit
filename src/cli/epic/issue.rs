//! The issue of an epic whose plan is approved: opened on the host when it is connected, `pending`
//! otherwise. The criteria are written by then, which is why it is not done when the epic opens.

use crate::adapters::git::Repository;
use crate::adapters::{forges, project_files};
use crate::cli::documents::DocumentError;
use crate::core::forge;
use crate::formats::epic as epic_file;
use crate::formats::plan::Epic;

/// The text of `epic.md` with its `Issue:` line, and what to tell about it. An epic that has an
/// issue, or has it pending, keeps it.
pub fn open(
    repository: &Repository,
    epic: &Epic,
    text: &str,
) -> Result<(String, Option<String>), DocumentError> {
    if epic_file::has_issue(text) {
        return Ok((text.to_owned(), None));
    }
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let (forge, connection) = forges::connect(repository, &config)?;
    let (value, said) = if connection.is_connected() {
        let title = format!("{} {}", epic.id, epic.name);
        match forge.create_issue(&repository.root, &title, &body(epic, text)) {
            Ok(number) => {
                let reference = forge::reference(forge.name(), number);
                (reference.clone(), format!("Its issue is {reference}."))
            }
            Err(reason) => (
                "pending".to_owned(),
                format!(
                    "Its issue could not be opened ({reason}). It is pending; \
                     `devflow sync push` opens it."
                ),
            ),
        }
    } else {
        let said = format!(
            "It has no issue yet. It is pending; `devflow sync push` opens it when {} is \
             connected.",
            forges::pending_host(forge)
        );
        ("pending".to_owned(), said)
    };
    Ok((epic_file::with_issue(text, &value), Some(said)))
}

/// The goal, the limits and the criteria as the developer approved them.
fn body(epic: &Epic, text: &str) -> String {
    let criteria = epic_file::criteria(text).join("\n");
    format!(
        "Goal: {}\n\nOut of scope: {}\n\n## Epic criteria\n\n{criteria}\n",
        epic.goal, epic.scope
    )
}
