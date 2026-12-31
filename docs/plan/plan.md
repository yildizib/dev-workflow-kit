# Plan

Status: accepted (2026-12-21). Source: `docs/devflow-product-plan.md`, which also takes the place of `docs/product.md` for this project.

Until E05 is finished the flow is followed by hand. Until E08 is finished an epic enters `develop` by a pull request opened by hand. Release 0.1.0 is made by hand too, with its package, after every check has run on the release branch, because the release commands come with E09.

## Release 0.1.0: the daily loop, local and with GitHub

Must have:
- a project can be set up with one command
- no commit or push passes a red check, a secret or a permanent branch
- issues and pull requests follow the plan; without a connection the work continues locally
- Claude Code works within the rights the developer granted
- a task and an epic close only with proof written by devflow

### E01 skeleton
status: completed | depends: none
Goal: `devflow status` reads the plan and shows the releases and epics; the check commands of this project run.
Out of scope: every other command
Notes: Includes the spike: can the Claude Code hook mark the commands of the agent, and where does the model name for the AI tag come from?

### E02 install
status: completed | depends: E01
Goal: `devflow init` sets up a new or existing repository; `devflow setup check` says what is missing.
Out of scope: `update`, `migrate`
Notes: Brings the program copy, `.devflow/version`, the configuration, `.gitignore`, devflow's part of `AGENTS.md` and the hook files. A project that names another version than the installed one is refused until E10 can fetch it.

### E03 git-hooks
status: completed | depends: E02
Goal: A bad commit or push is stopped: failed checks, a secret, a missing ID, a permanent branch.
Out of scope: the agent's hooks
Notes: Commands: `secrets`, `hook` for `pre-commit`, `commit-msg` and `pre-push`. The proof lookup of `pre-push` comes with E05. The mark of an agent's commit is read here as the spike of E01 decides; the hook that sets it comes with E07. The hooks must also work on a branch without the kit, such as `gh-pages`: git skips a missing hook without a word.

### E04 plan
status: completed | depends: E02
Goal: The plan and the documents are created and checked by commands.
Out of scope: starting an epic
Notes: Commands: `product`, `brainstorm`, `plan`, `epic check`.

### E05 task-loop
status: completed | depends: E03, E04
Goal: A task goes from start to merge with proof, on this machine.
Out of scope: pull requests, issues, parallel tasks
Notes: Commands: `epic start`, `epic update`, all `task` commands. From here on the tasks of devflow are run with devflow.

### E06 github
status: completed | depends: E05
Goal: Issues and pull requests of a task are opened, merged and closed by the flow.
Out of scope: GitLab, Jira
Notes: Commands: `sync`, the remote part of `epic start` and of the `task` commands, work without a connection.

### E07 claude-code
status: completed | depends: E06
Goal: The agent works alone where it has the right, asks where it has not, and a new session continues from one file.
Out of scope: Codex, OpenCode
Notes: Commands: `rights`, `session`, `hook` for the events of Claude Code. The rights cover the `gh` commands too.

### E08 epic-close
status: completed | depends: E07
Goal: An epic is reviewed, tested, accepted and merged into `develop`, by pull request or locally.
Out of scope: releases
Notes: Commands: `epic review`, `verify`, `accept`, `close`, `cancel`.

### E11 hardening
status: completed | depends: E08
Goal: The GitHub write commands are proven against a real GitHub, the debts of E08 are paid, and the commands are tested on macOS and Linux.
Out of scope: releases, new commands
Notes: Runs before the release 0.1.0 is cut by hand. Tasks: T01 try `epic close`, `epic cancel` and the `gh` write commands against a throwaway private repository; T02 `epic cancel` makes the docs branch that carries the plan folder to `develop` and deletes the branches; T03 `epic verify` runs in the background; T04 command tests on macOS in an isolated tmux session and on Linux in Docker; T05 switch on `trackers: github` for this project, only after T01 is green. Pays the three debts of E08 in `docs/plan/debts.md`.

## Release 0.2.0: releases

Must have:
- the rights, proofs and bans hold in every agent tool the developer uses, through an adapter and not through the core (E16, E17)
- a merge into `main` needs a green full QA
- a release carries the compiled program, and git never does
- a first install is one line in the terminal (E15)

### E12 debts
status: completed | depends: E11
Goal: The three shortcuts that E11 left in `docs/plan/debts.md` are paid, before the release commands rely on the same GitHub steps.
Out of scope: new commands, the release commands (E09)
Notes: Tasks: T01 `sync push` closes the GitHub issues of the tasks that the plan says are completed, also when it has just opened them; T02 `epic verify` records the code it ran on, and `status` says whether its result is for the code of now; T03 `epic cancel` pushes the `docs/` branch before it deletes the epic branch on the remote, and keeps that branch when the push fails. Each task removes its debt from `docs/plan/debts.md`.

### E16 agent-core
status: completed | depends: E12
Goal: The core of devflow knows no agent by name; Claude Code becomes the first adapter of a contract that every agent tool can fill.
Out of scope: Codex and OpenCode (E17), a public and versioned contract
Notes: Tasks: T01 a neutral event and decision format (event kinds; tool kinds `shell`, `edit`, `subagent`, `other`; allow, ask, deny with a reason); T02 the adapter contract and its registry (can it ask, tool names to kinds, mark of the agent, source of the model, protected files, guide file, set up and remove); T03 the mark of the agent and the model source as a border of the core, decision record 0007 rewritten, so the steps that only the developer may run stay safe in a tool without a mark; T04 the Claude Code adapter, behaviour unchanged (the hook input and output, the fixed tool names, `.claude/settings.json` and `CLAUDE.md` move into it); T05 `setup <agent>`, `setup check` and `status` through the registry; T06 contract tests and an architecture rule: no agent name under `src/core`. Protected files and marks are the union of all registered adapters, so no agent can switch off the hooks of another. The tests of the Claude hooks stay as they are and prove that nothing changed. Source: `docs/brainstorm/2026-12-22-agent-adapters.md`.

### E17 agent-adapters
status: completed | depends: E16
Goal: Codex and OpenCode are held to the same rights, proofs and bans as Claude Code, through adapters that do not touch the core.
Out of scope: further agent tools
Notes: Tasks: T01 `setup codex` (`hooks.json`; an ask becomes a deny because Codex cannot ask; the review and trust of the hooks is named; the short timeout of `SessionEnd`); T02 `setup opencode` (a fixed plugin file that calls `devflow hook`, the events of a session, the model name, the `permission` block of `opencode.json` for what can be asked); T03 `init` and `migrate kit` choose the agent; T04 the two negative tests in a real session of each tool (`[manual]`): a write on the guide file and a push to `main` are denied. Each claim about a tool is checked against its version of that day when its task starts.

### E14 loose-ends
status: completed | depends: E16
Goal: Two small leftovers are closed: the isolated macOS test leaves nothing behind, and the hooks of Claude Code are proven in a real session.
Out of scope: new commands
Notes: Tasks: T01 `scripts/test-macos.sh` removes its tmux socket file; T02 `devflow setup claude` in this project and the two negative tests in a real session (a write on `CLAUDE.md` and `git push origin develop:main` are denied) (`[manual]`).

### E09 release
status: completed | depends: E12
Goal: A release reaches `main` after the full QA, with its notes and its compiled packages, by commands.
Out of scope: hotfix and release fix (E13), publishing pages
Notes: Commands: `release check`, `start`, `verify`, `ship`, `finish` (product document 6.10). Tasks: T01 `check` and `start`; T02 the release notes from the closed epics; T03 `verify`, the full QA with the secret scan over the whole history; T04 the packages, built from the tag in a clean copy with their checksums, for macOS on Apple Silicon and Linux x64, described under `package:` in `.devflow/config.yml`; T05 `ship`; T06 `finish`. Decisions: devflow does not write the version into the files of the project, the project owns its version file; the version is the argument of `release start` and must be higher than the last tag.

### E13 fix
status: completed | depends: E09
Goal: A hotfix reaches `main`, and a failure of the full QA is fixed on the release branch, each by a fix epic.
Out of scope: publishing pages
Notes: Commands: `fix start`, `verify`, `ship`, `finish` (product document 6.11). A fix epic is the only epic that may be open beside another one.

### E15 install-page
status: completed | depends: E09
Goal: Someone who installs devflow for the first time pastes one line into the terminal, and devflow is installed, also on a Mac where Gatekeeper blocks a program from a browser.
Out of scope: `update` of an installed devflow (E10)
Notes: One `curl ... | sh` line for macOS and Linux that picks the package of the platform, checks it against SHA256SUMS, and installs it into `~/.devflow`; it stops with a clear message on a platform that is not supported. The same line stands in `README.md`, in a part below what devflow is and solves, and on the page of `gh-pages`, whose design stays: it gets an Install part below "Why it exists" with its own menu entry, and its status part is brought up to date. The names of the packages and the place of the install are the ones of E09 and are taken over by E10. `gh-pages` is never changed without asking the developer.

## Release 0.3.0: forges and releases

Must have:
- a project can move to a newer devflow without losing its plan or configuration (E10, done)
- a release or a hotfix cannot be verified or shipped with a version number that the project itself does not report (E21)
- the debts that a small, self-contained change pays are paid, so the release does not carry them on (E24)
- the core of devflow knows no code host by name; local and GitHub are the first two adapters (E22)
- the packages of a release are built locally or on the host of the code, as the developer chooses, and no tag stands without its packages (E23)

### E10 update-and-migrate
status: completed | depends: E09, E15
Goal: An existing project moves to a new devflow version or into devflow.
Out of scope: more agent tools
Notes: Commands: `update`, `migrate kit`, `migrate all`. Decides how a version is fetched and checked. Brings the `.gitignore` groups of other languages, which `init` adds for the language it finds (11.1).

### E21 release-version
status: completed | depends: E10
Goal: A release or a hotfix cannot go on when the version that the project reports is not the version number of the release.
Out of scope: writing the version into a file for the project (6.10 stays: devflow writes it into no file)
Notes: Release 0.2.0 shipped a program that calls itself 0.1.0, because `Cargo.toml` was never raised and nothing looked. `.devflow/config.yml` names the command that prints the version of the project (for devflow `cargo pkgid`); the core knows no build tool. A release is checked where its version is already raised on `develop`: `release check` and `release start`, and once more in `release verify` and `release ship`. A hotfix raises its version inside its fix epic, so it is checked in `fix verify` and `fix ship`, not in `fix start`. Tasks: T01 the setting and the comparison in those commands; T02 this repository sets `Cargo.toml` and `Cargo.lock` to 0.3.0, writes `.devflow/version` from the kit and renews the copy in `.devflow/bin`, so the git hooks run 0.3.0 and the test of the own kit passes; T03 documents (product document 6.10 and 6.11, `docs/commands.md`).

### E24 debts
status: completed | depends: E21
Goal: The debts of earlier releases that need no new design are paid, and the records of debts that are already paid are closed.
Out of scope: debts that only a real run against GitHub can pay; signing the packages; a musl build; publishing pages; moving `release verify` into the background
Notes: Tasks: T01 a command of an agent that sets `DEVFLOW_COMMIT` is blocked by the hook of the tool (E09); T02 the lines of each agent tool in `.gitignore` move into the adapter of that tool, and the doubled record of this debt goes (E16); T03 the git hook reads the recorded model and refuses a tag that does not fit it, while a commit without a recorded model goes on as today until each adapter has proven that it records one (E16, decision record 0007); T04 the release notes list the release-fix epics (E13); T05 `install.sh` takes the newest release that has a package for the platform; the file on `gh-pages` changes only with the approval of the developer, by a pull request from a `pages/` branch (E15); T06 the records of E12 (the byte slice in `status` is gone) and E13 (the plan of a hotfix that changed on both sides is brought together, with a test) are closed with their proof. `migrate all --apply` keeps asking on standard input: a flag that answers for the developer would let an agent give the approval.

### E22 forge-core
status: completed | depends: E24
Goal: The core of devflow and the commands know no code host by name; local and GitHub are the first two adapters of a contract that another host can fill.
Out of scope: GitLab and Jira themselves, which are the epics that come after this contract
Notes: Today 13 files of `src/cli` call `github::` and 7 files of `src/core` name GitHub or `gh`. The contract covers issue, pull request, merge, release and the connection. The connection has three answers: local (no tracker), offline (a tracker that cannot be reached now) and connected. Local and offline merge on this machine through one path of the core, and offline is recorded as pending for `sync push`. The host is chosen by the existing `trackers:` setting (section 12), with no new setting; `local` is the adapter when none is named. The rules for the program of the host that an agent runs (`gh`) come from its adapter, and none is weaker. A test fails when `src/core` or `src/cli` names a host or its program, except the branch `gh-pages` and the files of the old kit. Behaviour does not change: the tests of today pass with the same expectations, as in E16. A tracker without a code host, such as Jira, gets its own part of the contract.
### E23 remote-packages
status: completed | depends: E22
Goal: At `release ship` the developer chooses whether the packages are built here or on the host of the code, and a release counts as shipped only with its checked packages.
Out of scope: signing the packages; building other targets than `macos_arm64` and `linux_x64`
Notes: `local` stays as it is (Docker, OrbStack). `remote` is the adapter of the host; for GitHub a workflow `.github/workflows/release.yml`, written by `init` and `migrate kit`, run by the tag and by hand with the tag as input, that builds the tag in a clean copy and attaches the packages with their checksums. `release ship` waits for the run and stops when it fails. It pays the two debts of E09: a package that cannot be built no longer leaves a tag without a release, and a published release is not published twice. The version check in `release ship` and `fix ship` gets a test of its own: E23 rewrites the package step of `release ship`, so the way to drive a ship that needs the developer's terminal is built there (the debt of E21). The wait for a run of the host is added to the contract of E22 here, where it is first used.

## Release 0.3.1: the notes of the field test fixes

Must have:
- the notes of the release say what E25 to E28 fixed, by finding
- the project raises its own version when a release starts

### E30 release-notes
status: completed | depends: E28
Goal: The notes of release 0.3.1 say what E25 to E28 changed, by finding of `docs/brainstorm/2026-12-28-field-test.md`.
Out of scope: code; E29
Notes: E25 to E28 stay in release 0.4.0, because a completed epic does not change its release. Release 0.3.1 is cut from `develop`, so it carries their code; this epic only writes down what that code does.

### E31 raise-version
status: in_progress | depends: E30
Goal: `release start` raises the version of this project, so that a release needs no epic only for its number.
Out of scope: the notes (E30); any other change of the release path
Notes: The version is in `Cargo.toml`, `Cargo.lock` and `.devflow/version`. The command of `raise_version:` changes the three, and the first use of it is release 0.3.1.

## Release 0.4.0: ready for any project

Must have:
- a release, a release fix and a hotfix go from start to end without a way out by hand (E25)
- a new project with a connected host starts without a detour, and its version is raised by the release (E26)
- a project that is not written in Rust gets the same proof and the same quiet daily work (E27)
- no gate of the product document can be walked around by accident (E28)
- every finding of the field test is tried again, and its result is written down (E29)

### E25 release-path
status: completed | depends: E23
Goal: A release, a release fix and a hotfix run from start to end with the steps that devflow names.
Out of scope: raising the version (E26); a real run against GitHub, which comes with the release itself
Notes: Findings of `docs/brainstorm/2026-12-28-field-test.md`: G15, G17, G18, G19, G20, G21, G23, G24, G30, G31. The approval compares the branch with its own base; a commit written by devflow needs no reading by the agent, while the scanner still runs; `setup:` runs in the copies of the QA, which move out of the project folder; the workflow of the host starts only when `release ship` starts it.

### E26 first-day
status: completed | depends: E25
Goal: A new project gets its host, its task branches and its version number without a detour.
Out of scope: other hosts than GitHub
Notes: Findings of `docs/brainstorm/2026-12-28-field-test.md`: G01, G03, G13, G14. New setting `raise_version:`, which changes what E21 left out of scope: the project gives the command, devflow runs it.

### E27 any-language
status: completed | depends: E26
Goal: A project in any language proves its criteria with every kind of test, and its everyday commands run without a question.
Out of scope: adapters for languages; rules for the tools of a language in the program
Notes: Findings of `docs/brainstorm/2026-12-28-field-test.md`: G05, G06, G07, G09, G10. New settings: `when:`, which says in which stage a check runs first, and the list `run:`. The commands of the project write one line for each test, `passed`, `failed` or `skipped`, and the command for the coverage decides itself; the program knows no language, no test tool and no report format, Rust included.

### E28 gates
status: completed | depends: E27
Goal: The gates that the product document describes hold: criteria of an epic, approvals, `kit/` and `docs/` branches, and checks that check something.
Out of scope: an agent that forges the mark of an approval on purpose
Notes: Findings of `docs/brainstorm/2026-12-28-field-test.md`: G04, G16, G27, G29, G32, G33. It needs the reports of E27. Epics that are approved already stay valid.

### E29 loose-ends
status: planned | depends: E28
Goal: The remaining findings are fixed, the documents say what the code does, and all 33 findings are tried again.
Out of scope: other new features; sub-agents, because the rule of one agent stays
Notes: Findings of `docs/brainstorm/2026-12-28-field-test.md`: G02, G08, G11, G12, G22, G25, G26, G28. The last task repeats every finding in the container of the field test and writes down the result of each. The documents that drift from the code are brought back in line: the head of `docs/devflow-product-plan.md` still says it is a draft and that nothing is built; debts in `docs/plan/debts.md` that look paid but are not marked, such as the `sh -c` of E24 and the runs against the real GitHub of E23, are checked and marked or kept. The debts of the review of E28 (2026-12-31) come in too: a new accepted document written by the editor, `Status: accepted` without a date, `devflow status` after a failed `epic verify` and after the proof is committed, and the demo that `epic accept` does not write again.

## Not planned yet

Parts of the product document that no epic covers so far:

- parallel tasks inside an epic (6.6)
- GitLab and Jira (section 12)
- adapters of further agent tools than Claude Code, Codex and OpenCode (section 10)
- a public and versioned contract of the neutral hook format
- publishing pages with a release (6.10, step 8)

## Change log

- 2026-12-21: hooks on a branch without the kit added to E03; the `.gitignore` groups of other languages added to E10. Both came up in E02, approved by the developer.
- 2026-12-21: the package of a release added to E09 and to release 0.1.0, because no epic covered it (asked by the developer).
- 2026-12-22: epic E11 hardening added before E09, which now depends on it. It pays the debts of E08, proves the GitHub write commands against a real GitHub and adds tests on macOS and Linux (asked by the developer).
- 2026-12-22: epic E12 debts added before E09, which now depends on it. It pays the three debts that the review of E11 wrote down (asked by the developer).
- 2026-12-22: epic E09 split: it keeps the `release` commands, the packages and the notes; the `fix` commands become the new epic E13 after it. Both were one epic, too large for tasks of a day (asked by the developer).
- 2026-12-22: epics E16 agent-core and E17 agent-adapters added to release 0.2.0, before E09: the core of devflow must know no agent by name, Claude Code becomes the first adapter, Codex and OpenCode follow (asked by the developer). Epic E14 loose-ends added (the test script of macOS and the real session test of the Claude hooks) and E15 install-page (one line to install devflow for the first time); E10 now also depends on E15. Order of work in release 0.2.0: E16, E17, E14, E09, E13, E15.
- 2026-12-23: 0.3.0, E21, E22, E23: The developer approved the order for release 0.3.0: E21 release-version, E22 forge-core, E23 remote-packages, after release 0.2.0 shipped with a program that reports 0.1.0.
- 2026-12-23: 0.3.0, E21, E22, E23: The developer approved the corrections of E21, E22 and E23 after the review of the order: the version check for a hotfix moves to fix verify and fix ship, E22 uses the trackers setting and a local adapter, E23 pays the two debts of E09.
- 2026-12-23: 0.3.0, E22, E24: The developer approved the epic E24 debts (T01 to T06) in release 0.3.0 before E22, and E22 now depends on E24.
- 2026-12-23: 0.3.0, E22, E23: The developer approved the three-state connection of E22 (local, offline, connected, with one local merge path in the core), the rules of the host program in E22, and the wait for a run of the host in E23.
- 2026-12-28: 0.4.0, E25, E26, E27, E28, E29: The developer approved release 0.4.0 with the epics E25 to E29, which fix the 33 findings of the field test of 0.3.0, instead of a hotfix 0.3.1
- 2026-12-29: E29: Asked by the developer: E29 also replaces the rule that one agent works alone with a number of sub-agents that the developer allows
- 2026-12-29: E27: Approved by the developer: the program knows no language, no test tool and no report format; results are plain lines, and when: sets the stage of a check
- 2026-12-31: E29: Decided by the developer on 2026-12-30 and 2026-12-31: the sub-agents leave E29 and the rule of one agent stays; E29 also brings the documents in line with the code and takes the debts of the review of E28
- 2026-12-31: 0.3.1, E30: The developer asked for release 0.3.1 of what is on develop; E25 to E28 are completed and keep release 0.4.0, so the new epic E30 release-notes carries release 0.3.1
- 2026-12-31: E31: Release 0.3.1 cannot start while the project reports 0.3.0, and this project names no `raise_version:`; the new epic E31 raise-version adds it and raises the version to 0.3.1
