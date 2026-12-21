//! The issue of a task that starts: opened on GitHub when it is connected, `pending` otherwise.

use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};
use crate::cli::documents::DocumentError;
use crate::formats::status_line::with_value;
use crate::formats::tasks::{ProofKind, Task};
use crate::formats::terms::EpicId;

/// The text of `tasks.md` with the `issue:` of the task filled in, and what to tell about it.
pub struct Issued {
    pub text: String,
    pub said: Option<String>,
}

/// A task that has an issue, or has it pending, keeps it. `epic_issue` is the number of the epic
/// issue, when there is one.
pub fn open(
    repository: &Repository,
    epic: EpicId,
    epic_issue: Option<u64>,
    task: &Task,
    text: String,
) -> Result<Issued, DocumentError> {
    if !task.issue.is_empty() {
        return Ok(Issued { text, said: None });
    }
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let connection = github::connection(repository, &config)?;
    let (value, said) = if connection.is_connected() {
        let title = format!("{epic}-{} {}", task.id, task.name);
        match github::create_issue(&repository.root, &title, &body(epic, epic_issue, task)) {
            Ok(number) => (
                format!("github#{number}"),
                format!("Its issue is github#{number}."),
            ),
            Err(reason) => (
                "pending".to_owned(),
                format!(
                    "Its issue could not be opened ({reason}). It is pending; \
                     `devflow sync push` opens it."
                ),
            ),
        }
    } else {
        let said = "It has no issue yet. It is pending; `devflow sync push` opens it when GitHub \
                    is connected.";
        ("pending".to_owned(), said.to_owned())
    };
    let moved = with_value(&text, task.line + 1, "issue", &value);
    Ok(Issued {
        text: moved.unwrap_or(text),
        said: Some(said),
    })
}

/// What the issue says: the epic it belongs to, the goal and the criteria as approved.
fn body(epic: EpicId, epic_issue: Option<u64>, task: &Task) -> String {
    let mut body = String::new();
    if let Some(number) = epic_issue {
        body += &format!("Part of #{number}.\n\n");
    }
    body += &format!("Goal: {}\n", task.goal);
    for criterion in &task.criteria {
        let mark = match criterion.proof {
            ProofKind::Task => "",
            ProofKind::Epic => " [epic]",
            ProofKind::Manual => " [manual]",
        };
        let id = format!("{epic}-{}-C{}{mark}", task.id, criterion.number);
        body += &format!("- [ ] {id}: {}\n", criterion.text);
    }
    body += &format!(
        "Out of scope: {}\nDocuments: {}\n",
        task.scope, task.documents
    );
    body
}
