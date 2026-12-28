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
use crate::core::forge::RunEnd;
use crate::core::forge::{Forge, PullRequest, State};
use crate::core::kit::MAIN;
use crate::core::release;
use crate::core::version;
use crate::formats::config::{Config, Package};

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
    if terminal::decide(&question)? != "yes" {
        return Ok(Err(format!(
            "release {version} was not shipped: the answer was not yes."
        )));
    }
    let built = match config.package.is_some() {
        true => ask_where_built(forge)?,
        false => Built::Here,
    };
    // The host builds from the tag it gets, so there is nothing to try here first.
    if config.package.is_some() && built == Built::Here {
        writeln!(
            out,
            "The packages are tried first, before anything is pushed"
        )?;
        if let Err(reason) = preflight(&repository, &version, &commit, &config, out)? {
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
        built,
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

/// Where the packages of a release are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Built {
    Here,
    OnTheHost,
}

/// A host can build the packages when its adapter brings a workflow for them. The project is
/// connected to it by then, or the ship would not have come as far as the question.
fn host_builds(forge: &dyn Forge) -> bool {
    !forge.host_files().is_empty()
}

/// Asks where the packages are built. Without a host that builds, they are built here and nothing
/// is asked. An empty answer, such as the end of the input, is `here`.
pub(crate) fn ask_where_built(forge: &dyn Forge) -> Result<Built, DocumentError> {
    if !host_builds(forge) {
        return Ok(Built::Here);
    }
    let host = forge.shown_name();
    let question =
        format!("Build the packages here or on {host}? Type here or host (Enter is here): ");
    Ok(match terminal::decide(&question)?.as_str() {
        "host" => Built::OnTheHost,
        _ => Built::Here,
    })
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
    /// Where the packages are built.
    pub built: Built,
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
        built,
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
    let folder = repository
        .common_folder()?
        .join("devflow/release")
        .join(version);
    fs::create_dir_all(&folder).map_err(DocumentError::Output)?;
    if *built == Built::Here {
        match going_on(root, *forge, &tag, &folder)? {
            Ok(None) => {}
            Ok(Some(run)) => {
                let host = forge.shown_name();
                return stop(
                    &done,
                    format!(
                        "the run {run} of {tag} still builds on {host}, and its packages would \
                         replace those built here. Wait until it ends, or cancel it on {host}"
                    ),
                );
            }
            Err(reason) => return stop(&done, reason),
        }
    }
    // The packages are built from the tag that is here, before it goes out: a package that cannot
    // be built leaves no tag on the remote.
    let assets = match (config.package.is_some(), built) {
        (true, Built::Here) => match built_packages(dir, out, repository, version)? {
            Ok(assets) => assets,
            Err(reason) => return stop(&done, reason),
        },
        _ => Vec::new(),
    };
    if let Err(error) = repository.push_tag(remote, &tag) {
        return stop(&done, error.to_string());
    }
    done.push(format!("the tag {tag} is set"));
    if let Some(before) = repository.commit_of(&format!("refs/heads/{MAIN}"))?
        && repository.is_before(&before, &merge)?
    {
        repository.move_branch(MAIN, &merge, Some(&before))?;
    }
    let notes_path = folder.join("notes.md");
    fs::write(&notes_path, notes).map_err(DocumentError::Output)?;
    if let (Some(description), Built::OnTheHost) = (&config.package, built) {
        let expected = expected_files(description, version);
        return match on_the_host(root, out, *forge, &tag, &folder, &expected)? {
            Ok(files) => Ok(Ok((merge, files))),
            Err(reason) => stop(&done, reason),
        };
    }
    // A release that the host has for the tag is not published a second time. One that lacks a
    // package, such as after a build on the host that failed, gets all of those built here.
    let expected = config
        .package
        .as_ref()
        .map(|description| expected_files(description, version))
        .unwrap_or_default();
    match forge.release_files(root, &tag) {
        Ok(Some(files)) if !missing(&expected, &files).is_empty() => {
            if let Err(reason) = forge.add_release_files(root, &tag, &assets) {
                return stop(
                    &done,
                    format!("the packages could not be added to the release of {tag} ({reason})"),
                );
            }
            writeln!(
                out,
                "The release of {tag} is on the host already: the packages built here were added."
            )?;
            return Ok(Ok((merge, assets.len())));
        }
        Ok(Some(files)) => {
            writeln!(
                out,
                "The release of {tag} is on the host already: not published again."
            )?;
            return Ok(Ok((merge, files.len())));
        }
        Ok(None) => {}
        Err(reason) => {
            return stop(
                &done,
                format!("the release of {tag} could not be looked up ({reason})"),
            );
        }
    }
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

/// The seconds that `devflow` looks for the run that it started, and the seconds that it waits for
/// it to end. `DEVFLOW_RUN_WAIT` sets both, for the tests.
const FIND_RUN: u64 = 30;
const WAIT_FOR_RUN: u64 = 1800;

fn run_seconds(default: u64) -> u64 {
    std::env::var("DEVFLOW_RUN_WAIT")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(default)
}

/// The names that the release of `version` must hold: an archive and a checksum file for every
/// target of the package setting, as `devflow release package` names them.
fn expected_files(description: &Package, version: &str) -> Vec<String> {
    let mut names = Vec::new();
    for target in description.targets.keys() {
        let archive = format!("{}-{version}-{target}.tar.gz", description.name);
        names.push(format!("{archive}.sha256"));
        names.push(archive);
    }
    names.sort();
    names
}

/// Those of the `expected` files that a release does not hold.
fn missing<'a>(expected: &'a [String], held: &[String]) -> Vec<&'a str> {
    expected
        .iter()
        .filter(|name| !held.contains(name))
        .map(String::as_str)
        .collect()
}

/// Holds the number of the run that the ship started, in the folder of the release.
const RUN: &str = "run";

fn not_followed(tag: &str, reason: &str) -> String {
    format!("the run of {tag} could not be followed ({reason})")
}

/// The run that an earlier call started for `tag`, when it has not ended.
fn going_on(
    root: &Path,
    forge: &dyn Forge,
    tag: &str,
    folder: &Path,
) -> Result<Result<Option<u64>, String>, DocumentError> {
    let started = project_files::text(folder, RUN)?.and_then(|text| text.trim().parse().ok());
    Ok(
        match started.map(|run| forge.wait_for_run(root, tag, run, 0)) {
            Some(Ok(RunEnd::Unfinished)) => Ok(started),
            Some(Err(reason)) => Err(not_followed(tag, &reason)),
            _ => Ok(None),
        },
    )
}

/// The packages are built on the host. The release with the notes is made first, the run is
/// started and waited for, and the release must then hold every package. A run that an earlier
/// call started and that still goes on is waited for instead; no other run counts.
/// Gives the number of files of the release.
fn on_the_host(
    root: &Path,
    out: &mut dyn Write,
    forge: &dyn Forge,
    tag: &str,
    folder: &Path,
    expected: &[String],
) -> Result<Result<usize, String>, DocumentError> {
    let host = forge.shown_name();
    // First, so that a run that ends in the meantime is seen by the files that it brought.
    let going_on = match going_on(root, forge, tag, folder)? {
        Ok(run) => run,
        Err(reason) => return Ok(Err(reason)),
    };
    match forge.release_files(root, tag) {
        Ok(Some(held)) if missing(expected, &held).is_empty() => {
            writeln!(out, "The release of {tag} holds every package already.")?;
            return Ok(Ok(held.len()));
        }
        Ok(Some(_)) => {}
        Ok(None) => {
            let title = format!("Release {}", tag.trim_start_matches('v'));
            let notes = folder.join("notes.md");
            if let Err(reason) = forge.create_release(root, tag, &title, &notes, &[]) {
                return Ok(Err(format!("the release could not be made ({reason})")));
            }
        }
        Err(reason) => {
            return Ok(Err(format!(
                "the release of {tag} could not be looked up ({reason})"
            )));
        }
    }
    let run = match going_on {
        Some(run) => run,
        None => match forge.start_run(root, tag, run_seconds(FIND_RUN)) {
            Ok(Some(run)) => {
                project_files::put(folder, RUN, &format!("{run}\n"))?;
                writeln!(out, "The run {run} of {tag} was started on {host}.")?;
                run
            }
            Ok(None) => {
                return Ok(Err(format!(
                    "no run of {tag} started on {host}, although it was asked for one"
                )));
            }
            Err(reason) => {
                return Ok(Err(format!(
                    "the run of {tag} could not be started ({reason})"
                )));
            }
        },
    };
    writeln!(
        out,
        "The packages are built on {host}: waiting for the run {run}."
    )?;
    match forge.wait_for_run(root, tag, run, run_seconds(WAIT_FOR_RUN)) {
        Ok(RunEnd::Passed) => {}
        Ok(RunEnd::Failed(how)) => {
            return Ok(Err(format!(
                "the run {run} of {tag} failed ({how}). The next `ship` starts a new one."
            )));
        }
        Ok(RunEnd::Unfinished) => {
            return Ok(Err(format!(
                "the run {run} of {tag} did not end in time. The next `ship` goes on waiting for it."
            )));
        }
        Ok(RunEnd::NoRun) => {
            return Ok(Err(not_followed(
                tag,
                &format!("{host} does not list run {run}"),
            )));
        }
        Err(reason) => return Ok(Err(not_followed(tag, &reason))),
    }
    let held = match forge.release_files(root, tag) {
        Ok(Some(held)) => held,
        Ok(None) => {
            return Ok(Err(format!(
                "the run passed, but {host} has no release of {tag}"
            )));
        }
        Err(reason) => {
            return Ok(Err(format!(
                "the release of {tag} could not be looked up ({reason})"
            )));
        }
    };
    let missing = missing(expected, &held);
    if !missing.is_empty() {
        return Ok(Err(format!(
            "the run passed, but the release of {tag} lacks {}",
            missing.join(", ")
        )));
    }
    Ok(Ok(held.len()))
}

/// Builds the packages of `version` here and lists the files that belong to the release.
fn built_packages(
    dir: &Path,
    out: &mut dyn Write,
    repository: &Repository,
    version: &str,
) -> Result<Result<Vec<std::path::PathBuf>, String>, DocumentError> {
    writeln!(out, "Packages")?;
    match package(dir, version, out)? {
        Ok(Exit::Passed) => {}
        Ok(_) => return Ok(Err("a package could not be built".to_owned())),
        Err(reason) => return Ok(Err(reason)),
    }
    let made = repository
        .common_folder()?
        .join("devflow/release")
        .join(version);
    let mut assets = Vec::new();
    for entry in fs::read_dir(&made).map_err(DocumentError::Output)? {
        let path = entry.map_err(DocumentError::Output)?.path();
        if path
            .extension()
            .is_some_and(|ext| ext == "gz" || ext == "sha256")
        {
            assets.push(path);
        }
    }
    assets.sort();
    Ok(Ok(assets))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::forges;
    use crate::formats::config::Tracker;

    #[test]
    fn e23_t05_c1_the_host_is_offered_only_when_its_adapter_has_a_workflow() {
        assert!(host_builds(forges::of(&[Tracker::Github])));
        assert!(!host_builds(forges::of(&[])));
    }
}
