# Adding a host

A host is where the issues and the pull requests of a project live, such as GitHub. The core and the commands know it only through the contract in `src/core/forge.rs` (decision record 0010). They call no function of an adapter and name no host, which a test keeps (`tests/architecture/forge_callers.rs`).

A new host adds three things.

1. **An adapter** in `src/adapters/`, such as `src/adapters/github.rs`, that fills the contract.
2. **A line in the registry**, `all_adapters` in `src/adapters/forges.rs`.
3. **A name for `trackers:`**: the variant of `Tracker` in `src/formats/config.rs` that `trackers: <name>` reads, and the arm of `of` in the registry that gives its adapter.

Nothing in `src/core` or `src/cli` changes. The contract test `tests/functional/forge_contract.rs` runs against every adapter in the registry, so it covers the new one as soon as the line is there.

## What the adapter fills

The contract is four traits. An adapter implements each method; the line says what the method answers.

**`Tracker`**, the issues:
- `create_issue` opens an issue and gives its number.
- `close_issue` closes it as done, with a comment.
- `close_issue_not_planned` closes it as not planned, with a comment.
- `issue_state` says whether it is open or closed.

**`CodeHost`**, the pull requests and the releases:
- `find_pull_request` finds the newest pull request of a branch, among those into a base when one is given.
- `create_pull_request` opens one and gives its number.
- `squash_pull_request` merges it as one commit, only while its head is the commit that was checked.
- `merge_pull_request` merges it with a merge commit, under the same condition.
- `pull_state` says whether it is open, merged or closed.
- `pull_request_ends` gives the branch that a pull request merges into and the branch that it comes from, by one operation. The hook of the agent uses it to ask for a merge into `main` or `gh-pages` and for a merge of a `kit/` branch; when it fails, the merge is asked.
- `create_release` publishes the release of a tag with its notes and files.
- `add_release_files` adds files to the release of a tag and replaces those with the same name. The default refuses it.
- `start_run` starts the run that builds the release of a tag, looks for it up to a number of seconds and gives its number. It never gives the number of an older run; it gives none when the new one did not show up.
- `wait_for_run` waits up to a number of seconds for the run with that number and says how it ended: passed, failed (with how), not listed by the host, or not ended in time. A host that builds nothing does not fill `start_run`, `wait_for_run` and `release_files`; the default refuses them.
- `release_files` names the files that the release of a tag holds, or says that there is no release. `release ship` uses it to check that every package is there.

**`Forge`**, the host as a whole:
- `name` is the name for `trackers:` and for a reference in a plan (`github` makes `github#41`).
- `shown_name` is the name that devflow shows to the developer (`GitHub`).
- `connection` says whether the host can be reached now: *local* (no tracker, or no remote), *offline* (named, with a remote, but it does not answer; the reason is given) or *connected*. Ask nothing of the host when the answer is already known.
- `host_program` gives the `HostProgram` below when an agent runs a program of the host. The default is none.
- `host_files` gives the files that the host needs in a project that names it, such as the workflow that builds a release. Such a workflow runs the command of `setup:` before the build, as devflow does in its own copies, and fails when it fails. No pushed tag may start it: `release ship` does, when the developer chose the host. `init` and `migrate kit` write the files when they are missing. `migrate kit` also renews one that is still as a released devflow wrote it, which it knows by the IDs in `older`; whoever changes such a file after a release adds the ID of its text there (`git rev-parse <tag>:<path>`). One that the project changed is left and named. The default is none.
- `newest_devflow_release` and `devflow_release_files` give the addresses of the releases of devflow itself, when the host holds them. The default is none.

**`HostProgram`**, the program that an agent runs:
- `program` is its name as it is typed (`gh`).
- `effect` says what a command `<program> <group> <action>` does: only reads, writes and needs a right, merges a pull request (the developer's when it goes into a permanent branch or into one that is not known), is the developer's, can write anything, or is not known yet. A command that is not known is asked, never allowed. No rule may become weaker than it was.

No adapter starts a process in the core: whatever starts a program or reads a file is the adapter's business, and the core stays pure.

## The example

`GitHub` in `src/adapters/github.rs` is the real adapter. `LocalOnly` in `src/adapters/local.rs` is the answer for a project that names no tracker: it connects as local and refuses every operation on a host. The unit test of `src/core/forge.rs` fills the contract with a host that is none of the real ones; it is the shortest example.
