//! `devflow epic accept`: the developer looks at the demo and accepts the epic.

use std::path::Path;

use super::review::{self, ready};
use crate::adapters::git::Repository;
use crate::adapters::{agent, project_files, terminal};
use crate::cli::documents::{Answer, DocumentError, today};
use crate::cli::task::{OnEpic, seal};
use crate::formats::proof;

/// The proof of the epic, when it is green for `code`, written by devflow, and the review is
/// complete for it. `verify` is the command that makes the proof.
pub(crate) fn proved_and_reviewed(
    repository: &Repository,
    on: &OnEpic,
    code: &str,
    verify: &str,
) -> Result<Result<String, String>, DocumentError> {
    let name = format!("{} {}", on.epic.id, on.epic.name);
    let file = project_files::epic_proof_file(&on.epic);
    let again = format!("Run `{verify}` and commit the proof.");
    let Some(text) = project_files::text(&repository.root, &file)? else {
        return Ok(Err(format!("epic {name} has no proof. {again}")));
    };
    if proof::fingerprint(&text) != Some(code) {
        return Ok(Err(format!(
            "the proof of {name} is for other code. {again}"
        )));
    }
    let seal_name = format!("{}-epic", on.epic.id);
    if !seal::holds(repository, &seal_name, &file)? {
        return Ok(Err(seal::broken(&file).replace("task", "epic")));
    }
    if !proof::is_verified(&text) {
        return Ok(Err(format!(
            "the proof of {name} is not green; the results are in {file}. Correct that, then \
             `{verify}`."
        )));
    }
    if let Some(problem) = review::problem(repository, &on.epic, code)? {
        return Ok(Err(format!("{problem}. The review comes first.")));
    }
    Ok(Ok(text))
}

/// Records the acceptance in the proof of the epic, for the code that was verified.
pub fn accept(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let name = format!("{} {}", on.epic.id, on.epic.name);
    if !agent::developer_is_here() {
        let message = "only the developer accepts an epic. Ask them to run `devflow epic accept` \
                       in a terminal of their own.";
        return Ok(Err(message.to_owned()));
    }
    let code = match review::code(&repository)? {
        Ok(code) => code,
        Err(reason) => return Ok(Err(reason.replace("a review", "an acceptance"))),
    };
    let file = project_files::epic_proof_file(&on.epic);
    let seal_name = format!("{}-epic", on.epic.id);
    let text = match proved_and_reviewed(&repository, &on, &code, "devflow epic verify")? {
        Ok(text) => text,
        Err(reason) => return Ok(Err(reason)),
    };

    let date = today(root)?;
    let mut text = text;
    for (label, shows) in proof::open_rows(&text) {
        let question = format!("{label}: {shows}\nIs this so? Type yes or no: ");
        if terminal::decide(&question)? != "yes" {
            return Ok(Err(format!("{label} was not answered with yes.")));
        }
        match proof::with_answer(&text, &label, &date) {
            Some(answered) => text = answered,
            None => return Ok(Err(seal::broken(&file).replace("task", "epic"))),
        }
    }
    let demo = proof::demo(&text).unwrap_or_default();
    let question = format!("{demo}\nDo you accept the epic {name}? Type yes or no: ");
    if terminal::decide(&question)? != "yes" {
        return Ok(Err(format!(
            "{name} was not accepted: the answer was not yes."
        )));
    }
    project_files::change(root, &file, &proof::with_acceptance(&text, &date, &code))?;
    seal::set(&repository, &seal_name, &file)?;
    Ok(Ok(format!(
        "Epic {name} is accepted for the code {code}.\n\nNext step: commit {file}; then \
         `devflow epic close` merges the epic.\n"
    )))
}
