//! `devflow epic review`: the reading of the whole epic by the agent in the role of a reviewer.

use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::documents::{Answer, DocumentError, today};
use crate::cli::task::{self, OnEpic, add_debt, seal};
use crate::core::{review as rules, tasks};
use crate::formats::plan::Epic;
use crate::formats::review::{self, Review, State};

/// What the reviewer says.
#[derive(Debug, Clone, Copy)]
pub enum Reading<'a> {
    /// Nothing more was found in this code.
    Clean,
    Finding(State, &'a str),
}

/// The epic that is checked out, when its tasks are all closed and nothing is left to clean.
pub(crate) fn ready(repository: &Repository) -> Result<Result<OnEpic, String>, DocumentError> {
    let on = repository.branch.as_deref().unwrap_or_default();
    // A fix epic is open beside the open epic, and has no task branches to close.
    let is_fix = on.starts_with("hotfix/");
    if !is_fix && OnEpic::open(repository)?.as_deref() != Some(on) {
        let message = "this is not the branch of the open epic. `devflow status` shows which epic \
                       is open.";
        return Ok(Err(message.to_owned()));
    }
    let on = match OnEpic::find(repository, on)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    if is_fix {
        return Ok(Ok(on));
    }
    let open = on
        .tasks
        .iter()
        .filter(|task| !tasks::is_closed(task.status));
    let open: Vec<String> = open
        .map(|task| format!("{} {}", task.id, task.name))
        .collect();
    if !open.is_empty() {
        return Ok(Err(format!(
            "these tasks are not closed: {}. The review comes after the last task.",
            open.join(", ")
        )));
    }
    let left = task::leftovers(repository, &on)?;
    if !left.items.is_empty() {
        let list: Vec<String> = left.items.iter().map(ToString::to_string).collect();
        return Ok(Err(format!(
            "the finished tasks left {}. `devflow task clean` lists and deletes them.",
            list.join(", ")
        )));
    }
    Ok(Ok(on))
}

/// The file with the review of the epic.
pub(super) fn file(epic: &Epic) -> String {
    format!("{}/proofs/epic-review.md", project_files::epic_folder(epic))
}

/// The lines of the section of `epic.md` with this heading.
fn section(text: &str, heading: &str) -> Vec<String> {
    let lines = text.lines().skip_while(|line| *line != heading).skip(1);
    let lines = lines.take_while(|line| !line.starts_with("## "));
    lines
        .filter(|line| line.starts_with("- "))
        .map(str::to_owned)
        .collect()
}

/// The fingerprint of the code of the epic branch, when everything is committed.
pub(super) fn code(repository: &Repository) -> Result<Result<String, String>, DocumentError> {
    match repository.commit_of("HEAD")? {
        Some(commit) if repository.uncommitted_code()?.is_empty() => {
            Ok(Ok(repository.fingerprint(&commit)?.to_string()))
        }
        _ => Ok(Err(
            "a review is for committed code, and there are changes that are not committed."
                .to_owned(),
        )),
    }
}

/// Shows what to read, and against what.
pub fn show(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let folder = project_files::epic_folder(&on.epic);
    let about = project_files::text(&repository.root, &format!("{folder}/epic.md"))?;
    let about = about.unwrap_or_default();
    let criteria = section(&about, "## Epic criteria").join("\n  ");
    let state = match (
        code(&repository)?,
        project_files::text(&repository.root, &file(&on.epic))?,
    ) {
        (Ok(now), Some(text)) => match review::read(&text) {
            Some(review) => rules::problem_of("epic", Some(&review), &now, true)
                .map_or("The review of this code is complete.".to_owned(), |why| {
                    format!("There is a review, but {why}.")
                }),
            None => "There is no review yet.".to_owned(),
        },
        _ => "There is no review yet.".to_owned(),
    };
    let base = &on.cut_from;
    Ok(Ok(format!(
        "Read everything the epic changed as a reviewer: `git diff {base}...HEAD`\n\n\
         Does it do what the criteria of the epic say, and nothing that is out of scope?\n  {criteria}\n\
         Does it follow docs/coding-standards.md and the rules of the architecture?\n\n\
         {state}\n\n\
         Then record it. Nothing found:\n  devflow epic review clean\n\
         Each finding, and what became of it:\n  \
         devflow epic review finding open|fixed|debt <what>\n"
    )))
}

/// Writes what was said into the review file of the epic.
pub fn record(dir: &Path, reading: Reading) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let now = match code(&repository)? {
        Ok(now) => now,
        Err(reason) => return Ok(Err(reason)),
    };
    let name = format!("{}-review", on.epic.id);
    let file = file(&on.epic);
    let text = project_files::text(root, &file)?;
    if text.is_some() && !seal::holds(&repository, &name, &file)? {
        return Ok(Err(format!(
            "{file} is not as devflow wrote it on this computer. Delete it, and review the epic \
             again."
        )));
    }
    let base = format!("# {} {}: review of the epic\n", on.epic.id, on.epic.name);
    let text = text.unwrap_or(base);
    let date = today(root)?;
    let mut review = review::read(&text).unwrap_or_else(|| Review {
        code: String::new(),
        date: String::new(),
        findings: Vec::new(),
    });
    match reading {
        Reading::Clean => {
            let open = rules::open(&review);
            if !open.is_empty() {
                return Ok(Err(format!(
                    "these findings are open: {}. Say first whether each is fixed or a debt.",
                    open.join("; ")
                )));
            }
        }
        Reading::Finding(state, finding) => {
            rules::note(&mut review, state, finding);
            if state == State::Debt {
                add_debt(root, &date, &on.epic.id.to_string(), finding)?;
            }
        }
    }
    // That something is fixed says nothing about the rest of the new code.
    if !matches!(reading, Reading::Finding(State::Fixed, _)) || review.code.is_empty() {
        review.code.clone_from(&now);
    }
    review.date = date;
    project_files::put(root, &file, &review::with_by("epic", &text, &review, &now))?;
    seal::set(&repository, &name, &file)?;
    let next = match rules::problem_of("epic", Some(&review), &now, true) {
        Some(problem) => format!("Next step: {problem}."),
        None => format!(
            "The review of {} is complete. Next step: commit {file}.",
            on.epic.id
        ),
    };
    Ok(Ok(format!("Recorded in {file}.\n\n{next}\n")))
}

/// Why the epic is not reviewed for this code; `None` when it is.
pub(super) fn problem(
    repository: &Repository,
    epic: &Epic,
    now: &str,
) -> Result<Option<String>, DocumentError> {
    let text = project_files::text(&repository.root, &file(epic))?;
    let review = text.as_deref().and_then(review::read);
    Ok(rules::problem_of("epic", review.as_ref(), now, true))
}
