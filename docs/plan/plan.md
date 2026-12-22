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
- a merge into `main` needs a green full QA
- a release carries the compiled program, and git never does

### E12 debts
status: in_progress | depends: E11
Goal: The three shortcuts that E11 left in `docs/plan/debts.md` are paid, before the release commands rely on the same GitHub steps.
Out of scope: new commands, the release commands (E09)
Notes: Tasks: T01 `sync push` closes the GitHub issues of the tasks that the plan says are completed, also when it has just opened them; T02 `epic verify` records the code it ran on, and `status` says whether its result is for the code of now; T03 `epic cancel` pushes the `docs/` branch before it deletes the epic branch on the remote, and keeps that branch when the push fails. Each task removes its debt from `docs/plan/debts.md`.

### E09 release
status: planned | depends: E12
Goal: A release or a hotfix reaches `main` after the full QA.
Out of scope: publishing pages
Notes: Commands: `release`, `fix`. Packs only compiled files, built from the tag in a clean copy, and attaches them to the release with their checksums. Decides for which platforms.

## Release 0.3.0: existing projects

Must have:
- a project can move to a newer devflow without losing its plan or configuration

### E10 update-and-migrate
status: planned | depends: E09
Goal: An existing project moves to a new devflow version or into devflow.
Out of scope: more agent tools
Notes: Commands: `update`, `migrate kit`, `migrate all`. Decides how a version is fetched and checked. Brings the `.gitignore` groups of other languages, which `init` adds for the language it finds (11.1).

## Not planned yet

Parts of the product document that no epic covers so far:

- parallel tasks inside an epic (6.6)
- GitLab and Jira (section 12)
- Codex and OpenCode adapters (section 10)
- publishing pages with a release (6.10, step 8)

## Change log

- 2026-12-21: hooks on a branch without the kit added to E03; the `.gitignore` groups of other languages added to E10. Both came up in E02, approved by the developer.
- 2026-12-21: the package of a release added to E09 and to release 0.1.0, because no epic covered it (asked by the developer).
- 2026-12-22: epic E11 hardening added before E09, which now depends on it. It pays the debts of E08, proves the GitHub write commands against a real GitHub and adds tests on macOS and Linux (asked by the developer).
- 2026-12-22: epic E12 debts added before E09, which now depends on it. It pays the three debts that the review of E11 wrote down (asked by the developer).
