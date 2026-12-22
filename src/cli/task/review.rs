//! `devflow task review`: the reading of a task by the agent in the role of a reviewer.

use std::path::Path;

use super::Own;
use super::seal;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::documents::{Answer, DocumentError, today};
use crate::core::kit::DEBTS;
use crate::core::{criteria, epic, review as rules};
use crate::formats::proof;
use crate::formats::review::{self, Review, State};

/// What the reviewer says.
#[derive(Debug, Clone, Copy)]
pub enum Reading<'a> {
    /// Nothing more was found in this code.
    Clean,
    Finding(State, &'a str),
}

/// Shows what to read, and against what.
pub fn show(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let own = match Own::find(&repository)? {
        Ok(own) => own,
        Err(refused) => return Ok(Err(refused)),
    };
    let id = |number| criteria::id(own.epic.id, own.task.id, number);
    let list = own.task.criteria.iter();
    let list = list.map(|c| format!("  {}: {}\n", id(c.number), c.text));
    Ok(Ok(format!(
        "Read the whole change of the task as a reviewer: `git diff {}...HEAD`\n\n\
         Does it do what the criteria say, and nothing that is out of scope?\n{}\
         Does it follow docs/coding-standards.md and the rules of the architecture?\n\n\
         Then record it. Nothing found:\n  devflow task review clean\n\
         Each finding, and what became of it:\n  \
         devflow task review finding open|fixed|debt <what>\n",
        epic::branch(&own.epic),
        list.collect::<String>(),
    )))
}

/// Writes what was said into the proof of the task.
pub fn record(dir: &Path, reading: Reading) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let own = match Own::find(&repository)? {
        Ok(own) => own,
        Err(refused) => return Ok(Err(refused)),
    };
    let name = own.name();
    let file = project_files::proof_file(&own.epic, own.task.id);
    let code = match repository.commit_of("HEAD")? {
        Some(commit) if repository.uncommitted_code()?.is_empty() => {
            repository.fingerprint(&commit)?.to_string()
        }
        _ => {
            return Ok(Err(
                "a review is for committed code, and there are changes that are not committed."
                    .to_owned(),
            ));
        }
    };
    let text = project_files::text(root, &file)?;
    let Some(text) = text.filter(|text| proof::fingerprint(text) == Some(&code)) else {
        return Ok(Err(format!(
            "task {name} has no proof for this code. Run `devflow task verify` first."
        )));
    };
    if !seal::holds(&repository, &name, &file)? {
        return Ok(Err(seal::broken(&file)));
    }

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
                add_debt(root, &date, &name, finding)?;
            }
        }
    }
    // That something is fixed says nothing about the rest of the new code.
    if !matches!(reading, Reading::Finding(State::Fixed, _)) || review.code.is_empty() {
        review.code.clone_from(&code);
    }
    review.date = date;
    project_files::change(root, &file, &review::with(&text, &review, &code))?;
    seal::set(&repository, &name, &file)?;
    let next = match rules::problem(Some(&review), &code, true) {
        Some(problem) => format!("Next step: {problem}."),
        None => format!("The review of {name} is complete. Next step: commit {file}."),
    };
    Ok(Ok(format!("Recorded in {file}.\n\n{next}\n")))
}

/// Adds a line to the list of debts. The same one is not written twice.
pub fn add_debt(root: &Path, date: &str, task: &str, finding: &str) -> Result<(), DocumentError> {
    let text = project_files::text(root, DEBTS)?;
    let line = format!("{task}: {finding}");
    if let Some(text) = &text {
        if !text.lines().any(|other| other.ends_with(&line)) {
            let end = if text.ends_with('\n') { "" } else { "\n" };
            project_files::change(root, DEBTS, &format!("{text}{end}- {date}, {line}\n"))?;
        }
    } else {
        let text = format!("# Debts\n\nKnown shortcuts, the newest last.\n\n- {date}, {line}\n");
        project_files::create(root, DEBTS, &text)?;
    }
    Ok(())
}
