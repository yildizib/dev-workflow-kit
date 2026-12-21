//! The quick checks of a commit. They see exactly what is staged.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::HookError;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::adapters::shell;
use crate::cli::show;
use crate::core::checks::{self, Setting};
use crate::core::kit::CONFIG;
use crate::formats::config::Config;

/// How much text the names of the files may be. The system limits the arguments of a command.
const LONGEST_LIST: usize = 100_000;

/// Gives the reasons why the staged files must not be committed.
pub fn run(
    repository: &Repository,
    staged: &[PathBuf],
    out: &mut dyn Write,
) -> Result<Vec<String>, HookError> {
    let is_pages = |branch: &String| branch.starts_with("pages/");
    if repository.branch.as_ref().is_some_and(is_pages)
        || !staged.iter().any(|file| checks::is_code(file))
    {
        return Ok(Vec::new());
    }
    let mut folder = repository.root.clone();
    let mut is_new = false;
    let is_copy = !repository.is_as_staged()?;
    if is_copy {
        (folder, is_new) = repository.staged_copy()?;
        writeln!(
            out,
            "devflow: other changes are not staged, so the staged files are checked in {}",
            folder.display()
        )?;
    }
    let config = project_files::config(&folder)?.ok_or(HookError::NoConfiguration)?;
    let mut run = Run {
        folder: &folder,
        config: &config,
        files: arguments(&folder, staged),
        out,
    };
    if is_new && !run.setup()? {
        return Ok(vec![
            "the setup command failed, so nothing could be checked.".into(),
        ]);
    }
    let mut reasons = run.checks()?;
    // The copy can be from before a change of the dependencies.
    if !reasons.is_empty() && is_copy && !is_new && config.setup.is_some() && run.setup()? {
        reasons = run.checks()?;
    }
    Ok(reasons)
}

/// The staged files that are there; a deleted one cannot be checked. When there are too many,
/// none is named, and the commands check everything.
fn arguments(folder: &Path, staged: &[PathBuf]) -> Vec<OsString> {
    let there = staged.iter().filter(|file| {
        let file = folder.join(file);
        file.is_symlink() || file.exists()
    });
    // A name that starts with a dash would be read as an option.
    let files: Vec<_> = there
        .map(|file| match file.as_os_str().as_encoded_bytes() {
            [b'-', ..] => Path::new(".").join(file).into(),
            _ => file.clone().into_os_string(),
        })
        .collect();
    match files.iter().map(|file| file.len() + 1).sum::<usize>() {
        0..LONGEST_LIST => files,
        _ => Vec::new(),
    }
}

struct Run<'a> {
    folder: &'a Path,
    config: &'a Config,
    files: Vec<OsString>,
    out: &'a mut dyn Write,
}

impl Run<'_> {
    /// Gives whether the copy is ready.
    fn setup(&mut self) -> Result<bool, HookError> {
        match &self.config.setup {
            Some(command) => self.command("setup", command, &[]),
            None => Ok(true),
        }
    }

    fn checks(&mut self) -> Result<Vec<String>, HookError> {
        let config = self.config;
        let files = std::mem::take(&mut self.files);
        let (mut failed, mut without) = (Vec::new(), Vec::new());
        for (check, setting) in checks::of_a_commit(config) {
            let name = check.name();
            match setting {
                Setting::Command(command) => {
                    if !self.command(name, command, &files)? {
                        failed.push(name);
                    }
                }
                Setting::NotApplicable(_) => {}
                Setting::Empty | Setting::Missing => without.push(name),
            }
        }
        self.files = files;
        let mut reasons = Vec::new();
        if !failed.is_empty() {
            reasons.push(format!(
                "failed: {}. Correct it, stage the change with `git add` and commit again.",
                failed.join(", ")
            ));
        }
        if !without.is_empty() {
            reasons.push(format!(
                "no command for: {}. Name one under 'checks' in {CONFIG}, or give the reason \
                 under 'not_applicable', and stage the file too.",
                without.join(", ")
            ));
        }
        Ok(reasons)
    }

    fn command(
        &mut self,
        name: &str,
        command: &str,
        files: &[OsString],
    ) -> Result<bool, HookError> {
        show::start(self.out, name)?;
        let finished =
            shell::run(self.folder, command, files).map_err(|error| HookError::NotRun {
                command: command.to_owned(),
                error,
            })?;
        Ok(show::result(self.out, command, &finished)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_files_are_never_options_and_never_too_many() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let staged = ["Cargo.toml", "deleted.rs"].map(PathBuf::from);
        assert_eq!(arguments(here, &staged), ["Cargo.toml"]);
        let staged = vec![PathBuf::from("Cargo.toml"); LONGEST_LIST / 11 + 1];
        assert!(arguments(here, &staged).is_empty());
    }
}
