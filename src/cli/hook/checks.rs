//! The checks of a commit and of a push. They see exactly what is committed or pushed.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::HookError;
use crate::adapters::agents;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::adapters::shell;
use crate::cli::{plan, show};
use crate::core::checks::{self, Setting};
use crate::core::kit::CONFIG;
use crate::formats::config::{self, Config, Stage};

/// How much text the names of the files may be. The system limits the arguments of a command.
const LONGEST_LIST: usize = 100_000;

/// The quick checks of what is staged. Gives the reasons why it must not be committed.
pub fn of_a_commit(
    repository: &Repository,
    staged: &[PathBuf],
    out: &mut dyn Write,
) -> Result<Vec<String>, HookError> {
    let is_pages = |branch: &String| branch.starts_with("pages/");
    if repository.branch.as_ref().is_some_and(is_pages)
        || !staged
            .iter()
            .any(|file| checks::is_code(file, &agents::guide_files()))
    {
        return Ok(Vec::new());
    }
    let content = repository.staged_content()?;
    if is_first_setting(repository, staged, &content)? {
        return Ok(Vec::new());
    }
    let is_here = repository.is_as_staged()?;
    let kind = Kind {
        stage: Stage::Commit,
        then: "stage it with `git add` and commit again",
    };
    run(repository, &content, is_here, &kind, staged, out)
}

/// Whether the commit changes nothing but the configuration, beside documents, in a project that
/// has no code: no check command can exist yet, and none has anything to look at. A configuration
/// that cannot be read is no such setting, so its mistake is shown.
fn is_first_setting(
    repository: &Repository,
    staged: &[PathBuf],
    content: &str,
) -> Result<bool, HookError> {
    let guides = agents::guide_files();
    let mut code = staged.iter().filter(|file| checks::is_code(file, &guides));
    if !code.all(|file| file == Path::new(CONFIG)) {
        return Ok(false);
    }
    let text = repository.file_in(content, CONFIG)?;
    if !text.is_some_and(|text| config::read(CONFIG, &text).is_ok()) {
        return Ok(false);
    }
    let files = repository.files_in(content)?;
    let is_code = |file: &String| checks::is_code_of_project(Path::new(file), &guides);
    Ok(!files.iter().any(is_code))
}

/// The checks and tests of a task, for a commit that is pushed.
pub fn of_a_push(
    repository: &Repository,
    commit: &str,
    out: &mut dyn Write,
) -> Result<Vec<String>, HookError> {
    let content = repository.content(commit)?;
    // In this order: files with a conflict have no staged content, and are not as staged.
    let is_here = repository.is_as_staged()? && repository.staged_content()? == content;
    let kind = Kind {
        stage: Stage::Task,
        then: "commit it and push again",
    };
    run(repository, &content, is_here, &kind, &[], out)
}

/// The check of the plan, for a commit that is pushed. It always runs in the copy: a reference
/// must lead to a file of the commit, not to one that only lies in the working copy.
pub fn of_documents(
    repository: &Repository,
    commit: &str,
    out: &mut dyn Write,
) -> Result<Option<String>, HookError> {
    let approved = plan::approved_plan(repository, commit)?;
    let (folder, _) = repository.copy_of(&repository.content(commit)?)?;
    let passed = plan::check_documents(&folder, approved.as_deref(), out)?;
    Ok((!passed).then(|| {
        "the plan or a document it stands on has mistakes. Correct them, commit it and push again."
            .to_owned()
    }))
}

/// What the two hooks do differently.
struct Kind {
    stage: Stage,
    /// What the developer does after the correction.
    then: &'static str,
}

/// Runs the checks on exactly this content: in the working copy when it `is_here`, otherwise in
/// a copy.
fn run(
    repository: &Repository,
    content: &str,
    is_here: bool,
    kind: &Kind,
    files: &[PathBuf],
    out: &mut dyn Write,
) -> Result<Vec<String>, HookError> {
    let mut folder = repository.root.clone();
    let mut is_new = false;
    if !is_here {
        (folder, is_new) = repository.copy_of(content)?;
        writeln!(
            out,
            "devflow: your files hold other changes too, so the checks run in {}",
            folder.display()
        )?;
    }
    let config = project_files::config(&folder)?.ok_or(HookError::NoConfiguration)?;
    let mut run = Run {
        folder: &folder,
        config: &config,
        kind,
        files: arguments(&folder, files),
        out,
    };
    if is_new && !run.setup()? {
        return Ok(vec![
            "the setup command failed, so nothing could be checked.".into(),
        ]);
    }
    let mut reasons = run.checks()?;
    // The copy can be from before a change of the dependencies.
    if !reasons.is_empty() && !is_here && !is_new && config.setup.is_some() && run.setup()? {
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
    kind: &'a Kind,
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
        let (mut failed, mut without) = (None, Vec::new());
        for (check, setting) in checks::settings(config) {
            if !checks::runs_in(config, self.kind.stage, check) {
                continue;
            }
            let name = check.name();
            match setting {
                Setting::Command(command) => {
                    let line = checks::command(config, check, command);
                    if !self.command(name, &line, &files)? {
                        // The step is refused already; the checks after it would only take time.
                        failed = Some(name);
                        break;
                    }
                }
                Setting::NotApplicable(_) => {}
                Setting::Empty | Setting::Missing => without.push(name.to_owned()),
                Setting::Nothing(command) => {
                    without.push(format!("{name} (`{command}` does nothing)"));
                }
            }
        }
        self.files = files;
        let mut reasons = Vec::new();
        if let Some(failed) = failed {
            reasons.push(format!("failed: {failed}. Correct it, {}.", self.kind.then));
        }
        if !without.is_empty() {
            reasons.push(format!(
                "no command for: {}. Name one under 'checks' in {CONFIG}, or give the reason \
                 under 'not_applicable'. Then {}.",
                without.join(", "),
                self.kind.then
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
