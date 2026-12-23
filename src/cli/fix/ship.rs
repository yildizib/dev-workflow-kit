//! `devflow fix ship`: a verified hotfix goes into `main` with its tag and its release.

use std::io::Write;
use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{agent, project_files, terminal};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::cli::epic::{proved_and_reviewed, ready};
use crate::cli::release::{Publication, Standing, connection, full_qa, publish, standing};
use crate::core::release::{self, Part};
use crate::formats::epic as epic_file;
use crate::formats::plan::Fix;

const MAIN: &str = "main";

/// Ships the hotfix that is checked out as `version`: its own full QA, a pull request into
/// `main` with a merge commit, the tag, the packages and the release.
pub fn ship(
    dir: &Path,
    version: &str,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let on = match ready(&repository)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    match on.epic.fix {
        Some(Fix::Hotfix) => {}
        Some(Fix::Release) => {
            return Ok(Err(
                "this fix goes into a release, not into main: it is shipped in the release branch."
                    .to_owned(),
            ));
        }
        None => {
            return Ok(Err(
                "this is not a fix epic: `devflow release ship` ships a release.".to_owned(),
            ));
        }
    }
    if !agent::developer_is_here() {
        return Ok(Err(
            "only the developer ships a hotfix. Ask them to run `devflow fix ship <version>` in \
             a terminal of their own."
                .to_owned(),
        ));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed, and a hotfix ships what is committed."
                .to_owned(),
        ));
    }
    let tags = repository.tags()?;
    match release::next_patch(&tags) {
        Some(next) if next == version => {}
        Some(next) => {
            return Ok(Err(format!(
                "a hotfix is the next patch version after the last tag: {next}, not {version}."
            )));
        }
        None => {
            return Ok(Err(
                "there is no tag yet, so there is nothing to fix.".to_owned()
            ));
        }
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&commit)?.to_string();
    if let Err(reason) = proved_and_reviewed(&repository, &on, &code, "devflow fix verify")? {
        return Ok(Err(reason));
    }
    let (config, remote) = match connection(&repository)? {
        Ok(found) => found,
        Err(reason) => return Ok(Err(reason)),
    };
    let plan = project_files::plan(&repository.root)?;
    let Some(found) = plan.iter().find_map(|plan| release::find(plan, version)) else {
        return Ok(Err(format!(
            "the plan has no release {version}; `devflow fix start` adds it."
        )));
    };
    let about = project_files::text(
        &repository.root,
        &format!("{}/epic.md", project_files::epic_folder(&on.epic)),
    )?
    .unwrap_or_default();
    let part = Part {
        title: format!("{} {}", on.epic.id, on.epic.name),
        goal: on.epic.goal.clone(),
        criteria: epic_file::criteria(&about)
            .into_iter()
            .map(|line| line.trim_start_matches("- ").to_owned())
            .collect(),
    };
    let notes = release::notes(found, &[part]);
    let file = release::notes_file(version);
    if project_files::text(&repository.root, &file)?.as_deref() != Some(&notes) {
        project_files::put(&repository.root, &file, &notes)?;
        let message = format!("{}: Write the release notes of the hotfix", on.epic.id);
        repository.commit_as_devflow(&[&file], &message)?;
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    writeln!(out, "The full QA of the hotfix:")?;
    if full_qa(&repository, version, out)? != Ok(Exit::Passed) {
        return Ok(Err(
            "the full QA is not green. The failures are above; correct them and run \
             `devflow fix ship` again."
                .to_owned(),
        ));
    }
    let code = repository.fingerprint(&commit)?.to_string();
    if standing(&repository, version, &code)? != Standing::Green {
        return Ok(Err("the full QA is not green for this code.".to_owned()));
    }
    let tag = release::tag(version);
    let branch = crate::core::epic::branch(&on.epic);
    let question = format!(
        "{notes}\nShip hotfix {version}? This merges {branch} into {MAIN}, sets the tag {tag} and \
         publishes the release. Type yes or no: "
    );
    if terminal::ask(&question)? != "yes" {
        return Ok(Err(format!(
            "hotfix {version} was not shipped: the answer was not yes."
        )));
    }
    if let Some(description) = &config.package {
        writeln!(
            out,
            "The packages are tried first, before anything is pushed"
        )?;
        if let Err(reason) =
            crate::cli::release::preflight(&repository, version, &commit, description, out)?
        {
            return Ok(Err(format!(
                "the hotfix is not shipped: {reason}. Nothing was done on GitHub, in the remote \
                 or in the tags."
            )));
        }
    }
    let publication = Publication {
        version,
        branch: &branch,
        commit: &commit,
        notes: &notes,
        title: "Hotfix",
        merge_message: format!("{}: Merge the hotfix into {MAIN}", on.epic.id),
        again: "`devflow fix ship`",
    };
    let (merge, files) = match publish(dir, out, &repository, &config, &remote, &publication)? {
        Ok(done) => done,
        Err(reason) => return Ok(Err(reason)),
    };
    writeln!(
        out,
        "\nHotfix {version} is shipped: {MAIN} is at {merge:.7}, the tag is {tag}, and the \
         release is published with {files} files.\n\nNext step: `devflow fix finish` takes {branch} \
         back into develop."
    )?;
    Ok(Ok(Exit::Passed))
}
