//! The command side of the mark of an approval: a command that records an approval of the
//! developer runs for the developer at a terminal, and for an agent only when the hook asked the
//! developer for this command and these documents (see `core::approvals`).

use crate::adapters::agent;
use crate::adapters::approvals;
use crate::adapters::git::Repository;
use crate::core::approvals as rules;

/// What a command that was let in holds, so that it can use the mark up when it ends well.
pub struct Mark(Option<(Repository, String)>);

impl Mark {
    /// The command ended well: the next run is asked again. A mark that cannot be taken away
    /// stays, and only makes a second run of the same documents pass; it is no error of the
    /// command that did its work.
    pub fn used_up(self) {
        if let Some((repository, key)) = self.0 {
            let _ = approvals::end(&repository, &key);
        }
    }
}

/// Lets the command in `args` in, or says why not. Commands that record no approval, and the
/// developer at a terminal, need no mark.
pub fn enter(args: &[String]) -> Result<Mark, String> {
    let words = rules::words(args.iter().map(String::as_str));
    if !rules::is_approval(&words) || agent::developer_is_here() {
        return Ok(Mark(None));
    }
    let refused = |why: String| {
        format!(
            "`devflow {}` records an approval that only the developer gives, {why} The developer \
             runs it in a terminal of their own; in a tool that asks, the hook asks them for this \
             very command first. Run it again by itself, so that the hook can ask.",
            words.join(" ")
        )
    };
    let Ok(repository) = std::env::current_dir()
        .map_err(|_| ())
        .and_then(|dir| Repository::find(&dir).map_err(|_| ()))
    else {
        // No project, so no document to approve: the command says so itself.
        return Ok(Mark(None));
    };
    let key = approvals::key(&repository, &words)
        .map_err(|error| refused(format!("and its mark cannot be read ({error}).")))?;
    match approvals::begin(&repository, &key) {
        Ok(true) => Ok(Mark(Some((repository, key)))),
        Ok(false) => Err(refused(
            "and no question of the hook for this command and these documents is valid: none was \
             asked, it was asked more than ten minutes ago, or the documents changed since."
                .to_owned(),
        )),
        Err(error) => Err(refused(format!("and its mark cannot be used ({error})."))),
    }
}
