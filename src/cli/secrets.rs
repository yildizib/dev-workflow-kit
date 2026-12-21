//! `devflow secrets`: finds secrets before they get into git.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::adapters::agent;
use crate::adapters::git::{Blob, GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::ALLOWED;
use crate::core::secrets::allowed::{self, Allowed};
use crate::core::secrets::review::{Reading, Review};
use crate::core::secrets::{self, Finding};

/// How much of the ID of the staged content is shown and asked for.
const SHOWN: usize = 12;

/// `Ok(Ok(text))` tells what was done, `Ok(Err(reason))` why it is refused.
pub type Answer = Result<Result<String, String>, SecretsError>;

/// `scan`: searches the staged content.
pub fn scan(dir: &Path) -> Answer {
    Ok(match staged(&Repository::find(dir)?)? {
        Some(reason) => Err(reason),
        None => Ok("No secret found in what is staged.\n".to_owned()),
    })
}

/// `review`: shows the staged changes to the one who has to read them.
pub fn show(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    // What the scan finds must not be shown.
    if let Some(reason) = staged(&repository)? {
        return Ok(Err(reason));
    }
    let id = repository.staged_content()?;
    let changes = repository.staged_changes()?;
    if changes.is_empty() {
        return Ok(Ok("Nothing is staged.\n".to_owned()));
    }
    let id = &id[..SHOWN.min(id.len())];
    let changes = String::from_utf8_lossy(&changes);
    Ok(Ok(format!(
        "{changes}\nRead these changes. Look for what a pattern misses: a password in a comment, \
         in an example or in a document, a name or an address of a person.\n\
         Nothing found:  devflow secrets review {id} clean\n\
         Something:      devflow secrets review {id} finding \"<file>:<line> <what it is>\"\n"
    )))
}

/// `review <id> <result>`: records the reading for exactly the content that was shown.
pub fn review(dir: &Path, id: &str, result: Reading) -> Answer {
    let repository = Repository::find(dir)?;
    let content = repository.staged_content()?;
    if id.len() < SHOWN || !content.starts_with(id) {
        return Ok(Err(
            "the staged content is not the one with this ID. Read it with \
             `devflow secrets review`, which shows its ID."
                .to_owned(),
        ));
    }
    let known = record(&repository)?.filter(|review| review.content == content);
    if let Some(Review {
        result: Reading::Finding(what),
        ..
    }) = known
        && result == Reading::Clean
    {
        return Ok(Err(of_the_agent(&what)));
    }
    let text = match &result {
        Reading::Clean => "Recorded: nothing found. The commit can be made.\n",
        _ => "Recorded. The commit is stopped until the secret is taken out.\n",
    };
    write(&repository, &Review { content, result })?;
    Ok(Ok(text.to_owned()))
}

/// `allow <finding> <reason>`: the developer releases a false alarm.
pub fn allow(dir: &Path, finding: &str, reason: &str) -> Answer {
    if agent::is_running() {
        return Ok(Err(format!(
            "only the developer releases a finding. Ask them to look at it and to run this in \
             a terminal of their own: devflow secrets allow \"{finding}\" \"<reason>\""
        )));
    }
    if reason.trim().is_empty() {
        return Ok(Err("say why it is a false alarm.".to_owned()));
    }
    let repository = Repository::find(dir)?;
    if finding == "review" {
        let content = repository.staged_content()?;
        let review = record(&repository)?.filter(|review| review.content == content);
        let Some(Review {
            result: Reading::Finding(what),
            ..
        }) = review
        else {
            return Ok(Err(
                "the agent has recorded no finding for what is staged.".to_owned()
            ));
        };
        let reason = reason.to_owned();
        let result = Reading::Released { reason };
        write(&repository, &Review { content, result })?;
        return Ok(Ok(format!("Released for what is staged now: {what}\n")));
    }
    // A commit can hold one too, when no hook has seen it.
    let mut findings = findings(&repository, "", &repository.staged_blobs()?)?;
    if repository.has("HEAD")? {
        let new = repository.new_blobs("HEAD", None, None)?;
        findings.extend(self::findings(&repository, "", &new)?);
    }
    let found = findings.iter().find(|(found, _)| found.place() == finding);
    let Some((found, _)) = found else {
        return Ok(Err(format!(
            "there is no finding at '{finding}'. `devflow secrets scan` lists them, each with \
             its <file>:<line>:<column>."
        )));
    };
    let list = project_files::text(&repository.root, ALLOWED)?;
    // A list that cannot be read must not get longer.
    read(list.as_deref())?;
    let text = allowed::with(list.as_deref(), found, reason);
    let path = repository.root.join(ALLOWED);
    let written = path.parent().map_or(Ok(()), fs::create_dir_all);
    written
        .and_then(|()| fs::write(&path, text))
        .map_err(|error| SecretsError::NotWritten { file: path, error })?;
    repository.stage(ALLOWED)?;
    Ok(Ok(format!("Released and staged in {ALLOWED}: {found}\n")))
}

/// What was found in the staged content, without showing it in full.
pub fn staged(repository: &Repository) -> Result<Option<String>, SecretsError> {
    let findings = findings(repository, "", &repository.staged_blobs()?)?;
    if findings.is_empty() {
        return Ok(None);
    }
    let mut text = "the staged content looks like it holds secrets. Take them out and stage the \
         files again; replace every one that was pushed or shared before. A false alarm is \
         released by the developer with `devflow secrets allow <file>:<line>:<column> <reason>`:"
        .to_owned();
    for (finding, _) in findings {
        text += &format!("\n  {finding}");
    }
    Ok(Some(text))
}

/// What was found in the new files of the commits up to `commit`. The list of the last commit
/// counts for all of them, so a false alarm can be released after its commit.
pub fn committed(
    repository: &Repository,
    commit: &str,
    new: &[Blob],
) -> Result<Option<String>, SecretsError> {
    let findings = findings(repository, commit, new)?;
    if findings.is_empty() {
        return Ok(None);
    }
    let mut text = "the commits look like they hold secrets. Taking one out in a later commit is \
         not enough: change the commit that brings it with `git commit --amend` or a rebase. A \
         false alarm is released by the developer with \
         `devflow secrets allow <file>:<line>:<column> <reason>`, and the list is committed:"
        .to_owned();
    for (finding, commit) in findings {
        text += &format!("\n  {finding}");
        if let Some(commit) = commit {
            text += &format!(" in commit {}", &commit[..SHOWN.min(commit.len())]);
        }
    }
    Ok(Some(text))
}

/// Why a commit of the agent has to wait: its own reading is missing or found something.
pub fn not_reviewed(repository: &Repository) -> Result<Option<String>, SecretsError> {
    let content = repository.staged_content()?;
    let review = record(repository)?.filter(|review| review.content == content);
    Ok(match review.map(|review| review.result) {
        Some(Reading::Clean | Reading::Released { .. }) => None,
        Some(Reading::Finding(what)) => Some(of_the_agent(&what)),
        None => Some(
            "nobody has read these staged changes for secrets. `devflow secrets review` shows \
             them, and how to record the result."
                .to_owned(),
        ),
    })
}

fn of_the_agent(what: &str) -> String {
    format!(
        "the agent found a secret in the staged changes: {what}. Take it out, stage the file and \
         read again. A false alarm is released by the developer with \
         `devflow secrets allow review <reason>`."
    )
}

/// Everything found that is not released, each once and with its commit. The list counts as it
/// is in `commit`, or as it is staged when that is empty.
fn findings(
    repository: &Repository,
    commit: &str,
    blobs: &[Blob],
) -> Result<Vec<(Finding, Option<String>)>, SecretsError> {
    let list = repository.file_in(commit, ALLOWED)?;
    let allowed = read(list.as_deref())?;
    let mut findings: Vec<(Finding, Option<String>)> = Vec::new();
    repository.read(blobs, |blob, content| {
        for finding in secrets::scan(&blob.file, content) {
            // The same text comes again with every later change of the file.
            let is_known = blob.commit.is_some()
                && findings.iter().any(|(known, _)| known.mark == finding.mark);
            if !allowed.has(&finding) && !is_known {
                findings.push((finding, blob.commit.clone()));
            }
        }
    })?;
    Ok(findings)
}

fn read(list: Option<&str>) -> Result<Allowed, SecretsError> {
    Allowed::read(list.unwrap_or_default()).map_err(|line| SecretsError::BrokenList { line })
}

/// The last review of this working copy.
fn record(repository: &Repository) -> Result<Option<Review>, SecretsError> {
    let file = record_file(repository)?;
    match fs::read_to_string(&file) {
        Ok(text) => Ok(Review::read(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(GitError::Unreadable { file, error }.into()),
    }
}

fn write(repository: &Repository, review: &Review) -> Result<(), SecretsError> {
    let file = record_file(repository)?;
    let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
    folder
        .and_then(|()| fs::write(&file, review.text()))
        .map_err(|error| SecretsError::NotWritten { file, error })
}

fn record_file(repository: &Repository) -> Result<PathBuf, GitError> {
    Ok(repository.own_folder()?.join("devflow/secrets-review"))
}

#[derive(Debug)]
pub enum SecretsError {
    Git(GitError),
    File(FileError),
    BrokenList { line: usize },
    NotWritten { file: PathBuf, error: io::Error },
}

impl fmt::Display for SecretsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::BrokenList { line } => write!(
                f,
                "{ALLOWED}:{line} is no line of `devflow secrets allow`. Correct it and stage \
                 the file; `git log -p -- {ALLOWED}` shows how it was."
            ),
            Self::NotWritten { file, error } => {
                write!(f, "{} could not be written: {error}", file.display())
            }
        }
    }
}

impl From<GitError> for SecretsError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for SecretsError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}
