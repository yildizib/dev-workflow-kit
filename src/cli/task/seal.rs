//! How devflow knows a proof that it wrote itself: the hash of the file is kept in the git folder,
//! which no commit carries. In another clone the task is verified again.

use std::path::PathBuf;

use crate::adapters::git::{self, Repository};
use crate::adapters::project_files;
use crate::cli::documents::DocumentError;

fn place(repository: &Repository, task: &str) -> Result<(PathBuf, String), DocumentError> {
    let folder = repository.common_folder()?;
    Ok((folder, format!("devflow/proofs/{task}")))
}

/// Remembers the proof of `task` as it lies there now.
pub fn set(repository: &Repository, task: &str, file: &str) -> Result<(), DocumentError> {
    let (folder, seal) = place(repository, task)?;
    let hash = git::hash_of(&repository.root, &repository.root.join(file))?;
    Ok(project_files::put(&folder, &seal, &hash)?)
}

/// Whether nobody changed the proof since.
pub fn holds(repository: &Repository, task: &str, file: &str) -> Result<bool, DocumentError> {
    let (folder, seal) = place(repository, task)?;
    let Some(seal) = project_files::text(&folder, &seal)? else {
        return Ok(false);
    };
    if !project_files::exists(&repository.root, file)? {
        return Ok(false);
    }
    Ok(git::hash_of(&repository.root, &repository.root.join(file))? == seal)
}

pub fn broken(file: &str) -> String {
    format!(
        "{file} is not as devflow wrote it on this computer. Run `devflow task verify` again, \
         which writes it anew."
    )
}
