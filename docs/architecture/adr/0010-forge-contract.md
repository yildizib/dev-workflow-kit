# 0010: One contract between a host and the core
Status: accepted (2026-12-23)

## Context
Decision record 0003 says that GitHub is reached through the program `gh`, and decision record 0009 gave the agent tools one contract. For the host of the code the core kept no such border: 13 files of `src/cli` call `github::` and 7 files of `src/core` name GitHub or `gh`. A second host, such as GitLab or Jira, would change every one of them.

## Decision
The core knows a host in one contract (`src/core/forge.rs`; no process, no file):
1. **Tracker.** The issues of a project: open one, close it as done or as not planned, read its state. A tracker needs no code host, so a host such as Jira fills this part alone.
2. **Code host.** The pull requests and the releases: find the pull request of a branch (into a base when it is given), open one, merge it as a squash or with a merge commit while its head is still the commit that was checked, read its state and its base, publish the release of a tag.
3. **Forge.** A host that has both, with its name for `trackers:` and for a reference in a plan (`github`), the name that devflow shows (`GitHub`), and the connection.
4. **Connection.** It has three answers. *Local*: the project names no tracker, or has no remote. *Offline*: a tracker is named and a remote exists, but the host cannot be reached now, with the reason. *Connected*: the name of the repository. Local and offline merge on this machine through one path of the core, and offline is recorded as pending for `devflow sync push`; offline is a state of the host, not an adapter.
5. **Registry.** `src/adapters/forges.rs` finds an adapter by its name, and gives the adapter that `trackers:` names. A project that names none gets the local adapter, which answers local and refuses every operation on a host. A name that is not in the registry is refused with the names that exist.

## What stays as it was
The functions of the GitHub adapter are the same; the adapter gives them to the core under the names of the contract. The operations map to them one to one, and a test keeps the public functions of `github.rs` and the list of operations together: `pull_request` and `pull_request_into` are one operation, `find_pull_request`, with an optional base.

## Added by the later tasks of the epic
6. **Callers.** The commands of tasks, epics, sync, releases and fixes, `init` and the hook take their adapter from the registry and call no function of a host. Where a text names the host it asks the adapter for its shown name; a reference in a plan is written and read with the name of the adapter, so `github#41` is the reference of the adapter `github`.
7. **The program of the host that an agent runs.** An adapter may give a `HostProgram`: the name of the program (`gh`) and, for each of its commands, whether it only reads, writes and needs a right, merges into a permanent branch, is the developer's, or can write anything. The rules of the steps ask it and name no program. No rule became weaker: the same commands need the same rights, the same proof and the same developer.
8. **The releases of devflow itself.** The address that `devflow update` fetches from belongs to the adapter that holds the releases, not to the core.
9. **Tests.** A test scans `src/core` and `src/cli` for the names of a host and for calls of an adapter; what it lets pass is an allowlist with a reason for each entry (`gh-pages`, the files of the old kit that `migrate` knows, the forms of the secret tokens of a host). A contract test runs against every registered adapter. `docs/forge-adapters.md` says what a new host adds.

## Not decided here
- The wait for a run of the host is added to the contract where it is first used (E23).
- Which options of the program of a host take a value (`--repo`, `-R`) is still known by `subcommand` in the core; it is a recorded debt.
- The registry gives one forge per project, so a tracker alone next to the code host of another host cannot be chosen through it yet; it is a recorded debt.
- The contract is internal for now, as the neutral format of 0009 is.
