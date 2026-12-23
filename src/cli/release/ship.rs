//! `devflow release ship`: the verified release goes into `main` by a pull request, gets its tag
//! and is published with its notes and its packages.

use std::fs;
use std::io::Write;
use std::path::Path;

use super::package::{package, preflight};
use super::verify::{Standing, on_release, standing};
use super::{Found, check_version};
use crate::adapters::git::Repository;
use crate::adapters::{agent, forges, project_files, terminal};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::core::forge::{Forge, PullRequest, State};
use crate::core::release;
use crate::core::version;
use crate::formats::config::Config;

const MAIN: &str = "main";

/// Ships the release of the checked-out branch, for the code that the full QA was green for.
pub fn ship(dir: &Path, out: &mut dyn Write) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let version = match on_release(&repository) {
        Ok(version) => version,
        Err(reason) => return Ok(Err(reason)),
    };
    if !agent::developer_is_here() {
        return Ok(Err(
            "only the developer ships a release. Ask them to run `devflow release ship` in a \
             terminal of their own."
                .to_owned(),
        ));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed, and a release ships what is committed."
                .to_owned(),
        ));
    }
    let Some(commit) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let code = repository.fingerprint(&commit)?.to_string();
    let again = "Run `devflow release verify`.";
    match standing(&repository, &version, &code)? {
        Standing::Green => {}
        Standing::Missing => {
            return Ok(Err(format!("there is no full QA of this release. {again}")));
        }
        Standing::Other => {
            return Ok(Err(format!(
                "the full QA is for other code than this. {again}"
            )));
        }
        Standing::Red => {
            return Ok(Err(format!(
                "the full QA of this code is not green. {again}"
            )));
        }
    }
    match check_version(&repository, &commit, &version, "this branch")? {
        Ok(Found::Same) => {}
        Ok(Found::NotChecked) => writeln!(out, "{}", version::not_checked())?,
        Err(reason) => return Ok(Err(reason)),
    }
    let (config, remote, forge) = match connection(&repository)? {
        Ok(found) => found,
        Err(reason) => return Ok(Err(reason)),
    };
    let Some(notes) = repository.file_in(&commit, &release::notes_file(&version))? else {
        return Ok(Err(format!(
            "{} is not in the branch.",
            release::notes_file(&version)
        )));
    };
    let tag = release::tag(&version);
    let question = format!(
        "{notes}\nShip release {version}? This merges {branch} into {MAIN}, sets the tag {tag} \
         and publishes the release. Type yes or no: ",
        branch = release::branch(&version)
    );
    if terminal::ask(&question)? != "yes" {
        return Ok(Err(format!(
            "release {version} was not shipped: the answer was not yes."
        )));
    }
    if let Some(description) = &config.package {
        writeln!(
            out,
            "The packages are tried first, before anything is pushed"
        )?;
        if let Err(reason) = preflight(&repository, &version, &commit, description, out)? {
            return Ok(Err(format!(
                "the release is not shipped: {reason}. Nothing was done on {}, in the remote \
                 or in the tags.",
                forge.shown_name()
            )));
        }
    }
    let branch = release::branch(&version);
    let publication = Publication {
        version: &version,
        branch: &branch,
        commit: &commit,
        notes: &notes,
        title: "Release",
        merge_message: format!("Release {version}: Merge the release into {MAIN}"),
        again: "`devflow release ship`",
        forge,
    };
    let (merge, files) = match publish(dir, out, &repository, &config, &remote, &publication)? {
        Ok(done) => done,
        Err(reason) => return Ok(Err(reason)),
    };
    writeln!(
        out,
        "\nRelease {version} is shipped: {MAIN} is at {merge:.7}, the tag is {tag}, and the \
         release is published with {files} files.\n\nNext step: `devflow release finish` takes \
         {branch} back into {WORK}.",
        WORK = crate::core::kit::WORK
    )?;
    Ok(Ok(Exit::Passed))
}

/// The settings of the project, the remote and the host, when a pull request can be made on it.
pub(crate) fn connection(
    repository: &Repository,
) -> Result<Result<Connected, String>, DocumentError> {
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let remote = repository.remote()?;
    let (forge, connection) = forges::connect(repository, &config)?;
    let (true, Some(remote)) = (connection.is_connected(), remote) else {
        let host = forges::pending_host(forge);
        return Ok(Err(format!(
            "a release is shipped by a pull request on {host}: it needs a tracker that names it \
             ({}), a remote, and a connection to {host}. {connection}",
            forges::how_to_connect()
        )));
    };
    Ok(Ok((config, remote, forge)))
}

/// The settings of the project, its remote and its host.
pub(crate) type Connected = (Config, String, &'static dyn Forge);

/// What goes to the host: the branch, the pull request into `main`, the tag and the release.
pub(crate) struct Publication<'a> {
    pub version: &'a str,
    pub branch: &'a str,
    pub commit: &'a str,
    pub notes: &'a str,
    /// The first word of the pull request: `Release` or `Hotfix`.
    pub title: &'a str,
    pub merge_message: String,
    /// The command to run again after a failure, as the developer types it.
    pub again: &'a str,
    /// The host that the branch is merged on.
    pub forge: &'a dyn Forge,
}

/// Pushes the branch, merges its pull request into `main`, sets the tag, builds the packages and
/// publishes the release. Gives the merge commit and the number of files of the release.
pub(crate) fn publish(
    dir: &Path,
    out: &mut dyn Write,
    repository: &Repository,
    config: &Config,
    remote: &str,
    publication: &Publication<'_>,
) -> Result<Result<(String, usize), String>, DocumentError> {
    let root = &repository.root;
    let Publication {
        version,
        branch,
        commit,
        notes,
        title: kind,
        forge,
        ..
    } = publication;
    let tag = release::tag(version);
    let mut done: Vec<String> = Vec::new();
    let stop = |done: &[String], reason: String| {
        let seen = match done.is_empty() {
            true => format!("Nothing was done on {}.", forge.shown_name()),
            false => format!("Done: {}.", done.join(", ")),
        };
        Ok(Err(format!(
            "the release is not shipped: {reason}. {seen} Correct it and run {} again; what is \
             done is not repeated.",
            publication.again
        )))
    };
    if let Err(error) = repository.push_branch(remote, branch) {
        return stop(&done, error.to_string());
    }
    done.push(format!("{branch} is pushed"));
    if repository.remote_commit(remote, MAIN)?.is_none() {
        return stop(&done, format!("{MAIN} is not on {remote}"));
    }
    let existing = match forge.find_pull_request(root, branch, Some(MAIN)) {
        Ok(found) => found.filter(|found| found.state != State::Closed),
        Err(reason) => {
            return stop(
                &done,
                format!("the pull request could not be looked up ({reason})"),
            );
        }
    };
    let number = match &existing {
        Some(found) => found.number,
        None => {
            let title = format!("{kind} {version}");
            let body = format!("The release was verified and the developer said yes.\n\n{notes}");
            match forge.create_pull_request(root, MAIN, branch, &title, &body) {
                Ok(number) => {
                    done.push(format!("pull request #{number} is opened"));
                    number
                }
                Err(reason) => {
                    return stop(
                        &done,
                        format!("the pull request could not be opened ({reason})"),
                    );
                }
            }
        }
    };
    let merged = match existing {
        Some(PullRequest {
            state: State::Merged,
            ..
        }) => Ok(()),
        _ => forge.merge_pull_request(root, number, commit, &publication.merge_message, ""),
    };
    if let Err(reason) = merged {
        return stop(
            &done,
            format!("pull request #{number} could not be merged ({reason})"),
        );
    }
    done.push(format!("pull request #{number} is merged"));
    let merge = match repository.fetch_branch(remote, MAIN) {
        Ok(merge) => merge,
        Err(error) => return stop(&done, error.to_string()),
    };
    if !repository.is_before(commit, &merge)? {
        return stop(
            &done,
            format!("the merge of #{number} does not hold {branch}"),
        );
    }
    if repository.content(&merge)? != repository.content(commit)? {
        return stop(
            &done,
            format!(
                "the content of the merge commit is not the content of {branch}, so what was \
                 tried is not what would be tagged; {MAIN} got something else in the meantime. \
                 No tag is set"
            ),
        );
    }
    match repository.commit_of(&format!("refs/tags/{tag}"))? {
        Some(tagged) if tagged != merge => {
            return stop(
                &done,
                format!("the tag {tag} stands on another commit than the merge"),
            );
        }
        Some(_) => {}
        None => {
            if let Err(error) = repository.create_tag(&tag, &merge) {
                return stop(&done, error.to_string());
            }
        }
    }
    if let Err(error) = repository.push_tag(remote, &tag) {
        return stop(&done, error.to_string());
    }
    done.push(format!("the tag {tag} is set"));
    if let Some(before) = repository.commit_of(&format!("refs/heads/{MAIN}"))?
        && repository.is_before(&before, &merge)?
    {
        repository.move_branch(MAIN, &merge, Some(&before))?;
    }
    let mut assets = Vec::new();
    if config.package.is_some() {
        writeln!(out, "Packages")?;
        match package(dir, version, out)? {
            Ok(Exit::Passed) => {}
            Ok(_) => return stop(&done, "a package could not be built".to_owned()),
            Err(reason) => return stop(&done, reason),
        }
        let made = repository
            .common_folder()?
            .join("devflow/release")
            .join(version);
        let listed = fs::read_dir(&made).map_err(DocumentError::Output)?;
        for entry in listed {
            let path = entry.map_err(DocumentError::Output)?.path();
            if path
                .extension()
                .is_some_and(|ext| ext == "gz" || ext == "sha256")
            {
                assets.push(path);
            }
        }
        assets.sort();
    }
    let folder = repository
        .common_folder()?
        .join("devflow/release")
        .join(version);
    fs::create_dir_all(&folder).map_err(DocumentError::Output)?;
    let notes_path = folder.join("notes.md");
    fs::write(&notes_path, notes).map_err(DocumentError::Output)?;
    if let Err(reason) = forge.create_release(
        root,
        &tag,
        &format!("Release {version}"),
        &notes_path,
        &assets,
    ) {
        return stop(
            &done,
            format!("the release could not be published ({reason})"),
        );
    }
    Ok(Ok((merge, assets.len())))
}
