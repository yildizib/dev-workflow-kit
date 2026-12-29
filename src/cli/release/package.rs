//! `devflow release package <version>`: the compiled files of a release, built from its tag.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{package, project_files, shell};
use crate::cli::Exit;
use crate::cli::documents::DocumentError;
use crate::cli::show;
use crate::cli::task::set_up;
use crate::core::kit::CONFIG;
use crate::core::release;
use crate::formats::config::Config;

const NOT_SET_UP: &str = "the setup command failed";

/// Builds one archive for each described target, each in a fresh copy of the tagged code, and
/// writes the archives with their checksum files into the git folder, which no commit carries.
pub fn package(
    dir: &Path,
    version: &str,
    out: &mut dyn Write,
) -> Result<Result<Exit, String>, DocumentError> {
    let repository = Repository::find(dir)?;
    let tag = release::tag(version);
    let Some(commit) = repository.commit_of(&tag)? else {
        return Ok(Err(format!(
            "there is no tag {tag}: `devflow release ship` sets it, and the packages are built from it."
        )));
    };
    let content = repository.content(&commit)?;
    let (probe, _) = repository.copy_in(&format!("package-{version}"), &content)?;
    let Some(config) = project_files::config(&probe)? else {
        return Ok(Err(format!("{CONFIG} does not exist in {tag}.")));
    };
    let Some(description) = &config.package else {
        return Ok(Err(format!("{CONFIG} in {tag} has no `package:` part.")));
    };
    let missing = description.missing();
    if !missing.is_empty() {
        return Ok(Err(format!(
            "the package is not described completely, it lacks: {}.",
            missing.join(", ")
        )));
    }
    let target_folder = repository
        .common_folder()?
        .join("devflow/release")
        .join(version);
    fs::create_dir_all(&target_folder).map_err(|error| fail(&target_folder, &error))?;
    let mut failed = false;
    for (target, command) in &description.targets {
        let (folder, _) = repository.copy_in(&format!("package-{version}-{target}"), &content)?;
        if !set_up(&folder, &config, out)? {
            writeln!(out, "  {target:15}  not built: {NOT_SET_UP}")?;
            failed = true;
            continue;
        }
        show::start(out, target)?;
        let built = shell::run(&folder, command, &[]).map_err(|error| fail(&folder, &error))?;
        if !built.status.success() {
            writeln!(
                out,
                "build failed\n{}",
                String::from_utf8_lossy(&built.output)
            )?;
            failed = true;
            continue;
        }
        let absent: Vec<&String> = description
            .files
            .iter()
            .filter(|file| !folder.join(file).is_file())
            .collect();
        if !absent.is_empty() {
            writeln!(out, "the build left no file: {absent:?}")?;
            failed = true;
            continue;
        }
        let name = format!("{}-{version}-{target}.tar.gz", description.name);
        let archive = target_folder.join(&name);
        let sum = package::pack(&folder, &description.files, &archive)
            .and_then(|()| package::checksum(&archive));
        match sum {
            Ok(sum) => {
                let file = target_folder.join(format!("{name}.sha256"));
                fs::write(&file, format!("{sum}  {name}\n"))
                    .map_err(|error| fail(&file, &error))?;
                writeln!(out, "{name}  {sum:.12}")?;
            }
            Err(reason) => {
                writeln!(out, "{reason}")?;
                failed = true;
            }
        }
    }
    if failed {
        return Ok(Ok(Exit::Refused));
    }
    writeln!(
        out,
        "\nThe packages are in {}. They are no commit.",
        target_folder.display()
    )?;
    Ok(Ok(Exit::Passed))
}

/// Builds every target in a clean copy of `commit`, as `release package` does, but keeps nothing
/// and packs nothing: it says, before anything is done outside this machine, whether the
/// packages can be built. The error names the target that cannot.
pub fn preflight(
    repository: &Repository,
    version: &str,
    commit: &str,
    config: &Config,
    out: &mut dyn Write,
) -> Result<Result<(), String>, DocumentError> {
    let Some(description) = &config.package else {
        return Ok(Ok(()));
    };
    let missing = description.missing();
    if !missing.is_empty() {
        return Ok(Err(format!(
            "the package is not described completely, it lacks: {}.",
            missing.join(", ")
        )));
    }
    let content = repository.content(commit)?;
    for (target, command) in &description.targets {
        let (folder, _) = repository.copy_in(&format!("preflight-{version}-{target}"), &content)?;
        if !set_up(&folder, config, out)? {
            return Ok(Err(format!(
                "the package for {target} cannot be built: {NOT_SET_UP}"
            )));
        }
        show::start(out, target)?;
        let built = shell::run(&folder, command, &[]).map_err(|error| fail(&folder, &error))?;
        if !built.status.success() {
            writeln!(
                out,
                "build failed\n{}",
                String::from_utf8_lossy(&built.output)
            )?;
            return Ok(Err(format!("the package for {target} cannot be built")));
        }
        let absent: Vec<&String> = description
            .files
            .iter()
            .filter(|file| !folder.join(file).is_file())
            .collect();
        if !absent.is_empty() {
            writeln!(out, "the build left no file: {absent:?}")?;
            return Ok(Err(format!(
                "the build for {target} left no file: {absent:?}"
            )));
        }
        writeln!(out, "can be built")?;
    }
    Ok(Ok(()))
}

fn fail(file: &Path, error: &std::io::Error) -> DocumentError {
    DocumentError::Output(std::io::Error::new(
        error.kind(),
        format!("{}: {error}", file.display()),
    ))
}
