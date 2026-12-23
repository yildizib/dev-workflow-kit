# E22 forge-core: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E22-T01-C2 [epic]: ..., and one
that no test can prove E22-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E22-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 forge-contract
status: completed | issue: github#347 | branch: feature/E22-T01-forge-contract | pr: #348 (e7aced5) | depends: none
Goal: What a code host and an issue tracker give devflow is one contract, and every adapter is found in one registry.
- [x] E22-T01-C1: The contract in `src/core` has two parts: the tracker (open an issue, close it as done or as not planned, read its state) and the code host (find, open, squash and merge a pull request, read its state and base, publish a release). It also has the connection, with the three answers local, offline (with its reason) and connected (with the name of the repository), and the name that devflow shows for the host.
- [x] E22-T01-C2: Every public function of `src/adapters/github.rs` maps to one operation of the contract, and none is left without one.
- [x] E22-T01-C3: The registry in `src/adapters` gives the adapter that `trackers:` names, and the local adapter when none is named; a name that is not in it is refused with the names that exist. A test adapter in the core proves the contract.
Out of scope: moving a caller; the wait for a run (E23); an adapter of another host
Documents: docs/architecture/adr (new record 0010)

## T02 github-adapter
status: completed | issue: github#349 | branch: feature/E22-T02-github-adapter | pr: #350 (ecdfc3c) | depends: T01
Goal: Everything specific to GitHub is in one adapter, and its behaviour does not change.
- [x] E22-T02-C1: The GitHub adapter fills the contract with the same `gh` calls; the tests of `src/adapters/github.rs` pass with the same expectations.
- [x] E22-T02-C2: The answers of `gh` (missing, not logged in, not reached) and the messages that name GitHub and `https://cli.github.com` live in the adapter; `src/core/connection.rs` names no host.
Out of scope: the callers in `src/cli`
Documents: none

## T03 local-adapter
status: completed | issue: github#351 | branch: feature/E22-T03-local-adapter | pr: #352 (ce6b21a) | depends: T02
Goal: A project without a tracker is served by the local adapter, and the merge on this machine has one path in the core.
- [x] E22-T03-C1: The local adapter answers `local` for the connection and does nothing on a host; its tests show it.
- [x] E22-T03-C2: One function of the core makes the merge on this machine and gives the record `local (<commit>)` for the answer local and `pending (local <commit>)` for the answer offline; a unit test covers both.
Out of scope: the callers in `src/cli`
Documents: none

## T04 task-and-epic-use-it
status: completed | issue: github#353 | branch: feature/E22-T04-task-and-epic-use-it | pr: #354 (d1d6b79) | depends: T03
Goal: The commands of tasks and epics reach the host only through the contract.
- [x] E22-T04-C1: `task finish`, `task issue`, `epic close`, `epic issue` and `epic cancel` call no `github::` function and take the adapter from the registry; a local or offline merge goes through the one path of T03.
- [x] E22-T04-C2: Their functional tests pass with the same expectations, including the texts that name GitHub.
Out of scope: sync, release, fix, init
Documents: none

## T05 sync-release-fix-use-it
status: completed | issue: github#355 | branch: feature/E22-T05-sync-release-fix-use-it | pr: #356 (76eaa41) | depends: T04
Goal: The other commands reach the host only through the contract.
- [x] E22-T05-C1: `sync`, `sync push`, `release ship`, `release finish`, `fix ship`, `fix finish`, `init` and the pre-tool-use hook call no `github::` function.
- [x] E22-T05-C2: The reference `github#41` in a plan is read with the name of the adapter, and no plan file changes; the tests of these commands pass with the same expectations.
Out of scope: the rules of the agent for `gh`
Documents: none

## T06 host-rules-of-the-agent
status: completed | issue: github#357 | branch: feature/E22-T06-host-rules-of-the-agent | pr: #358 (9239835) | depends: T05
Goal: The rules for the program of the host that an agent runs come from its adapter, and none is weaker.
- [x] E22-T06-C1: The GitHub adapter names its program `gh` and says which of its commands only read, which write, which merge into a permanent branch and which can write anything; `src/core/steps.rs` names no host program.
- [x] E22-T06-C2: Every test of today for the steps of `gh` passes with the same expectation (allow, ask or block, with its reason).
Out of scope: the program of another host; the `sh -c` debt of E24
Documents: none

## T07 contract-tests
status: completed | issue: github#359 | branch: feature/E22-T07-contract-tests | pr: #360 (f3f4a17) | depends: T06
Goal: The border is guarded by tests, and a new host can be added with them.
- [x] E22-T07-C1: A test fails when a file under `src/core` or `src/cli` calls `github::` or names `github`, `GitHub` or `gh`, except on an allowlist in the test that gives a reason for each entry (`gh-pages`; the files of the old kit in `migrate`).
- [x] E22-T07-C2: The address of the releases of devflow itself (`src/core/update.rs`) lives in the adapter that fetches them.
- [x] E22-T07-C3: One contract test runs against every registered adapter, and a guide says what a new host adds: an adapter, a line in the registry and a name for `trackers:`.
Out of scope: GitLab and Jira
Documents: docs/forge-adapters.md (new), docs/architecture/adr (the record of T01)
