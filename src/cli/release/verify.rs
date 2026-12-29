//! `devflow release verify`: the full QA on the release branch, and its proof.

use std::io::Write;
use std::path::Path;

use super::{Found, check_version};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::Exit;
use crate::cli::documents::{DocumentError, today};
use crate::cli::secrets;
use crate::cli::task::{changed_code, run_prepared};
use crate::core::kit::CONFIG;
use crate::core::release;
use crate::core::version;
use crate::formats::config::Stage;

/// Where the proof of a release is kept: in the git folder, which no commit carries, because the
/// release branch takes no commit of its own.
pub fn proof_file(version: &str) -> String {
    format!("devflow/release/{version}.md")
}

/// The version of the release branch that is checked out.
pub(super) fn on_release(repository: &Repository) -> Result<String, String> {
    repository
        .branch
        .as_deref()
        .and_then(|branch| branch.strip_prefix("release/"))
        .map(ToOwned::to_owned)
        .ok_or_else(|| {
            "this is not a release branch. `devflow release start <version>` cuts one, and \
             `git switch release/<version>` goes back to it."
                .to_owned()
        })
}

/// What the proof of the full QA says about the code of now.
#[derive(Debug, PartialEq, Eq)]
pub enum Standing {
    /// No proof was written.
    Missing,
    /// A proof for other code.
    Other,
    Red,
    Green,
}

/// Whether a proof is there for exactly this fingerprint, and whether it is green.
pub fn standing(
    repository: &Repository,
    version: &str,
    code: &str,
) -> Result<Standing, DocumentError> {
    let folder = repository.common_folder()?;
    let Some(text) = project_files::text(&folder, &proof_file(version))? else {
        return Ok(Standing::Missing);
    };
    if !text
        .lines()
        .any(|line| line == format!("Fingerprint: {code}"))
    {
        return Ok(Standing::Other);
    }
    Ok(match text.lines().any(|line| line == "Result: verified") {
        true => Standing::Green,
        false => Standing::Red,
    })
}

pub fn verify(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let version = match on_release(&repository) {
        Ok(version) => version,
        Err(reason) => return Ok(Err(reason)),
    };
    let after = Next {
        ship: "devflow release ship".to_owned(),
        failed: format!(
            "`devflow fix start <topic> --release {version}` opens a fix epic for the failures of \
             this run. `devflow release verify` runs again after `devflow fix ship`."
        ),
    };
    full_qa(&repository, &version, &after, out)
}

/// What the full QA names as the next step, which is not the same for a release and a hotfix.
pub(crate) struct Next {
    /// The command that ships.
    pub ship: String,
    /// What to do after a failure.
    pub failed: String,
}

/// The code files that differ from the last release; every one when there is no release yet.
fn changed_since_last_release(
    repository: &Repository,
    commit: &str,
) -> Result<Vec<String>, DocumentError> {
    let Some((major, minor, patch)) = release::last_version(&repository.tags()?) else {
        return changed_code(repository, None, commit);
    };
    let last = release::tag(&format!("{major}.{minor}.{patch}"));
    changed_code(repository, Some(&last), commit)
}

/// The full QA of the checked-out code, and its proof for `version`: on a release branch, and for
/// a hotfix before it ships.
pub(crate) fn full_qa(
    repository: &Repository,
    version: &str,
    next: &Next,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    if !repository.uncommitted_code()?.is_empty() {
        return Ok(Err(
            "the QA is for committed code, and there are changes that are not committed."
                .to_owned(),
        ));
    }
    match check_version(repository, &commit, version, "this branch")? {
        Ok(Found::Same) => {}
        Ok(Found::NotChecked) => writeln!(out, "{}", version::not_checked())?,
        Err(reason) => return Ok(Err(reason)),
    }
    let code = repository.fingerprint(&commit)?.to_string();
    let (folder, _) = repository.copy_in("release", &repository.content(&commit)?)?;
    let Some(config) = project_files::config(&folder)? else {
        return Ok(Err(format!("{CONFIG} does not exist.")));
    };
    writeln!(
        out,
        "The full QA runs on a frozen copy in {}",
        folder.display()
    )?;
    // Nothing is narrowed to what changed: every check of the project, and every test. Only the
    // command of `coverage` is told what changed since the last release.
    let changed = changed_since_last_release(repository, &commit)?;
    let mut outcome = run_prepared(&folder, &config, Stage::Epic, &changed, out)?;
    writeln!(out, "\nSecret scan over the whole history of the branch")?;
    let history = repository.history_blobs(&commit)?;
    let found = secrets::committed(repository, &commit, &history)?;
    if let Some(text) = &found {
        writeln!(out, "{text}")?;
        outcome
            .problems
            .push("the history holds secrets".to_owned());
    } else {
        writeln!(
            out,
            "  clean: {} files of every commit were read",
            history.len()
        )?;
    }
    let mut proof = format!(
        "# Release {version}: full QA\n\nFingerprint: {code}\nDate: {}\n\n## Checks\n\n",
        today(&repository.root)?
    );
    for (name, result) in &outcome.checks {
        proof += &format!("- {name}: {result}\n");
    }
    proof += &match &found {
        None => "- history secret scan: clean\n".to_owned(),
        Some(_) => "- history secret scan: found secrets\n".to_owned(),
    };
    proof += &match outcome.problems.is_empty() {
        true => "\nResult: verified\n".to_owned(),
        false => format!("\nResult: not verified: {}\n", outcome.problems.join(", ")),
    };
    project_files::put(&repository.common_folder()?, &proof_file(version), &proof)?;
    let tag = release::tag(version);
    if outcome.problems.is_empty() {
        writeln!(
            out,
            "\nRelease {version} is verified for the code {code:.12}.\n\nNext step: the developer \
             decides on `{}`, which sets the tag {tag}.",
            next.ship
        )?;
        Ok(Ok(Exit::Passed))
    } else {
        writeln!(
            out,
            "\nRelease {version} is not verified: {}.\n\nNext step: {}",
            outcome.problems.join(", "),
            next.failed
        )?;
        Ok(Ok(Exit::Refused))
    }
}
