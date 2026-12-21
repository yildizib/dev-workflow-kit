//! `devflow task finish`: checks a task once more and merges it into the branch of its epic.

use std::path::Path;

use super::{Own, seal};
use crate::adapters::git::{self, Repository};
use crate::adapters::{agent, project_files, terminal};
use crate::cli::documents::{Answer, DocumentError, today};
use crate::cli::epic::{check_open, newest};
use crate::cli::secrets;
use crate::core::kit::CONFIG;
use crate::core::message::{self, is_tag};
use crate::core::{criteria, cycle, documents, epic, review as review_rules};
use crate::formats::status_line::with_value;
use crate::formats::tasks::{self, ProofKind};
use crate::formats::terms::Status;
use crate::formats::{proof, review};

/// What was found to be in order, and what the merge is made of.
struct Ready {
    own: Own,
    /// The branch of the epic, and its newest commit.
    branch: String,
    base: String,
    head: String,
    /// The proof file and its text.
    file: String,
    proof: String,
    message: String,
    /// The last lines of a message: the model of the agent.
    trailers: String,
}

pub fn finish(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let ready = match ready(&repository)? {
        Ok(ready) => ready,
        Err(reason) => return Ok(Err(format!("nothing was merged: {reason}"))),
    };
    let proof = match answered(&repository, &ready)? {
        Ok(proof) => proof,
        Err(reason) => return Ok(Err(format!("nothing was merged: {reason}"))),
    };
    merge(&repository, &ready, &proof)
}

/// Checks everything again, without trusting a hook or the status.
fn ready(repository: &Repository) -> Result<Result<Ready, String>, DocumentError> {
    let root = &repository.root;
    let own = match Own::find(repository)? {
        Ok(own) => own,
        Err(refused) => return Ok(Err(refused)),
    };
    let name = own.name();
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. The proof is committed too.".to_owned(),
        ));
    }
    let mut shown = Vec::new();
    if !check_open(repository, &mut shown)? {
        return Ok(Err(format!(
            "the documents of the epic have mistakes:\n\n{}",
            String::from_utf8_lossy(&shown)
        )));
    }

    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&head)?.to_string();
    let file = project_files::proof_file(&own.epic, own.task.id);
    let again = "Run `devflow task verify` and commit the proof.";
    let Some(proof) = project_files::text(root, &file)? else {
        return Ok(Err(format!("task {name} has no proof. {again}")));
    };
    if proof::fingerprint(&proof) != Some(&code) {
        return Ok(Err(format!(
            "the proof of {name} is for other code. {again}"
        )));
    }
    if !seal::holds(repository, &name, &file)? {
        return Ok(Err(seal::broken(&file)));
    }
    let mut unproven = Vec::new();
    for criterion in &own.task.criteria {
        let label = criteria::label(own.epic.id, own.task.id, criterion);
        let result = proof::result(&proof, &label).unwrap_or("missing");
        let expected = match criterion.proof {
            ProofKind::Task => "green",
            ProofKind::Epic | ProofKind::Manual => "open",
        };
        if result != expected {
            unproven.push(format!("{label} is {result}"));
        }
    }
    if !unproven.is_empty() {
        return Ok(Err(format!("{}. {again}", unproven.join(", "))));
    }
    // A red check leaves the criteria green and the task open.
    if own.task.status != Status::Verified {
        return Ok(Err(format!(
            "task {name} is {} and not verified. {again}",
            own.task.status
        )));
    }
    let Some(config) = project_files::config(root)? else {
        return Ok(Err(format!("{CONFIG} does not exist.")));
    };
    let read = review::read(&proof);
    let required = config.values.task_review_required;
    if let Some(problem) = review_rules::problem(read.as_ref(), &code, required) {
        return Ok(Err(format!("{problem}.")));
    }

    let branch = epic::branch(&own.epic);
    let base = match newest(repository, &branch)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    if !repository.is_before(&base, &head)? {
        return Ok(Err(format!(
            "{branch} has commits that this branch does not have. Take them in with \
             `git merge {base:.12}`, then run `devflow task verify` again."
        )));
    }
    let changed = repository.changed(&base, &head)?;
    let missing = documents::missing(&own.task.documents, &changed);
    if !missing.is_empty() {
        return Ok(Err(format!(
            "the task names documents that it did not change: {}. Change them, or say in {} why \
             not: `Documents: <name> (no change: <reason>)`.",
            missing.join(", "),
            own.file
        )));
    }
    let new = repository.blobs_since(&head, &base)?;
    if let Some(found) = secrets::committed(repository, "HEAD", &new)? {
        return Ok(Err(found));
    }
    git::can_commit(root)?;

    let texts = repository.log("%B", &base, &head)?;
    let trailers = trailers(&texts);
    if agent::is_running() && !trailers.lines().any(is_tag) {
        return Ok(Err(message::Refused::Tag.to_string()));
    }
    let subjects = texts.iter().filter_map(|text| text.lines().next());
    let mut of_task = subjects.filter(|line| line.starts_with(&format!("{name}: ")));
    let message = of_task.next().map(ToOwned::to_owned);
    let message = message.unwrap_or_else(|| format!("{name}: {}", own.task.name));
    Ok(Ok(Ready {
        own,
        branch,
        base,
        head,
        file,
        proof,
        message,
        trailers,
    }))
}

/// The tags of the models and the other authors in the messages of the task, each once.
fn trailers(texts: &[String]) -> String {
    let is_author = |line: &&str| line.to_ascii_lowercase().starts_with("co-authored-by: ");
    let lines = || {
        texts
            .iter()
            .flat_map(|text| text.lines())
            .map(str::trim_end)
    };
    let mut found: Vec<&str> = Vec::new();
    for line in lines()
        .filter(|l| is_tag(l))
        .chain(lines().filter(is_author))
    {
        if !found.contains(&line) {
            found.push(line);
        }
    }
    found.join("\n")
}

/// The proof with the answers to the `[manual]` criteria. Only the developer gives them.
fn answered(
    repository: &Repository,
    ready: &Ready,
) -> Result<Result<String, String>, DocumentError> {
    let own = &ready.own;
    let mut proof = ready.proof.clone();
    let criteria = own.task.criteria.iter();
    let manual: Vec<_> = criteria.filter(|c| c.proof == ProofKind::Manual).collect();
    if manual.is_empty() {
        return Ok(Ok(proof));
    }
    if agent::is_running() || !terminal::is_interactive() {
        return Ok(Err(format!(
            "task {} has criteria that only the developer answers. Ask them to run `devflow task \
             finish` in a terminal of their own.",
            own.name()
        )));
    }
    let date = today(&repository.root)?;
    for criterion in manual {
        let label = criteria::label(own.epic.id, own.task.id, criterion);
        let question = format!("{label}: {}\nIs this so? Type yes or no: ", criterion.text);
        if terminal::ask(&question)? != "yes" {
            return Ok(Err(format!("{label} was not answered with yes.")));
        }
        match proof::with_answer(&proof, &label, &date) {
            Some(text) => proof = text,
            None => return Ok(Err(seal::broken(&ready.file))),
        }
    }
    Ok(Ok(proof))
}

/// Makes both commits first and then moves the branch of the epic over them in one step.
fn merge(repository: &Repository, ready: &Ready, proof: &str) -> Answer {
    let own = &ready.own;
    let name = own.name();
    let with_trailers = |subject: &str| match ready.trailers.is_empty() {
        true => subject.to_owned(),
        false => format!("{subject}\n\n{}", ready.trailers),
    };
    let message = with_trailers(&ready.message);
    let merged = repository.commit_content(&ready.head, &ready.base, &message)?;

    let moved = cycle::move_task(&own.text, &own.tasks, own.task.id, Status::Completed);
    let text = match moved {
        Ok(text) => text,
        Err(reason) => return Ok(Err(format!("nothing was merged: {reason}"))),
    };
    let place = format!("local ({merged:.7})");
    let text = with_value(&text, own.task.line + 1, "pr", &place).unwrap_or(text);
    let answered = own.task.criteria.iter();
    let answered = answered.filter(|c| c.proof == ProofKind::Manual);
    let answered: Vec<_> = answered.map(|criterion| criterion.line).collect();
    let text = tasks::with_ticks(&text, &answered, true);
    let files = [(&*own.file, &*text), (&*ready.file, proof)];
    let content = repository.content_with(&merged, &files)?;
    let message = format!("{}: Record {} as completed", own.epic.id, own.task.id);
    let last = repository.commit_content(&content, &merged, &with_trailers(&message))?;

    let before = repository.commit_of(&format!("refs/heads/{}", ready.branch))?;
    repository.move_branch(&ready.branch, &last, before.as_deref())?;
    if let Err(error) = repository.switch(&ready.branch) {
        repository.move_back(&ready.branch, before.as_deref());
        return Err(error.into());
    }
    seal::set(repository, &name, &ready.file)?;
    let push = match repository.remote()? {
        Some(remote) => format!("`git push {remote} {}`", ready.branch),
        None => "go on with the epic; there is no remote to push to".to_owned(),
    };
    Ok(Ok(format!(
        "Task {name} is completed: {merged:.7} on {}.\n\nNext step: {push}.\n",
        ready.branch
    )))
}
