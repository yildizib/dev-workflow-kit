//! Functional tests: they run the real program.

mod adapter_contract;
mod codex_hooks;
// The rule of the architecture tests that the core names no tool; it runs here too, because
// `devflow task verify` reads the results of the tests of this crate.
#[path = "../architecture/agent_names.rs"]
mod agent_names;
mod brainstorm;
mod claude_hooks;
mod cli;
mod epic;
mod epic_accept;
mod epic_cancel;
mod epic_close;
mod epic_issue;
mod epic_review;
mod epic_start;
mod epic_update;
mod epic_verify;
mod fingerprint;
mod github_proof;
mod hook_branches;
mod hook_bypass;
mod hook_checks;
mod hook_edit;
mod hook_events;
mod hook_message;
mod hook_push;
mod hook_push_proof;
mod hook_secrets;
mod hook_tool;
mod hooks;
mod init;
mod init_existing;
mod own_hooks;
mod own_kit;
mod plan;
mod platform_tests;
mod product;
mod program_copy;
mod repository;
mod rights;
mod session;
mod setup;
mod status;
mod sync_differences;
mod sync_push;
mod sync_status;
mod task_clean;
mod task_finish;
mod task_issue;
mod task_pull_request;
mod task_review;
mod task_start;
mod task_verify;
mod trackers_on;
mod trusted_copy;
