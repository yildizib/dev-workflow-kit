# devflow commands

Reference for every command. The [README](../README.md) is the overview; the design is in [devflow-product-plan.md](devflow-product-plan.md).

Exit codes: `0` passed, `1` something is not in order, `2` wrong use or an error of devflow itself.

Some steps belong to the developer alone: they need a terminal of their own, and a command of an agent is refused. They are marked **developer**.

- [Project](#project): `init`, `status`, `setup check`, `setup <agent>`, `session`
- [Product and plan](#product-and-plan): `product`, `brainstorm`, `plan`
- [Epic](#epic): `epic start`, `check`, `update`, `review`, `verify`, `accept`, `close`, `cancel`
- [Task](#task): `task start`, `block`, `verify`, `review`, `finish`, `clean`, `next`
- [Release](#release): `release check`, `start`, `verify`, `package`, `ship`, `finish`
- [Install](#install): `install.sh`, `update`
- [Migrate](#migrate): `migrate kit`, `migrate all`
- [Fix](#fix): `fix start`, `fix start --release`, `fix verify`, `fix ship`, `fix finish`
- [GitHub](#github): `sync status`, `sync push`
- [Agent rights and hooks](#agent-rights-and-hooks): `rights`, the hooks of Claude Code
- [Git hooks and secrets](#git-hooks-and-secrets): `hook`, `secrets`
- [Configuration](#configuration): `.devflow/config.yml`
- [Criteria and proofs](#criteria-and-proofs)

## Project

### `devflow init [--agent <tool>]... [--tracker <host>]`

Sets devflow up: the configuration, `.gitignore`, `AGENTS.md`, `CLAUDE.md`, the folders for documents and the git hooks.

`--agent <tool>` names an agent tool that the project works with (`claude`, `codex`, `opencode`; once for each tool, or with commas: `--agent=claude,codex`). For each named tool `init` writes its guide file, when it has one of its own, and the hooks of devflow into its hooks file, in the same commit; a hooks file that the project has already keeps what it holds. A name that devflow does not know is refused with the names that it knows, and nothing is written. Without `--agent`, in a terminal, `init` asks which tools the project works with; an empty answer, or no terminal, gives what `init` always wrote: `CLAUDE.md` and no hooks of an agent tool (`devflow setup <agent>` sets those up later). `devflow migrate kit` will take the same choice when it comes (E10).

`--tracker <host>` names the host with the issues and pull requests (`github`). `init` then writes `trackers: github` into the configuration and the release workflow of the host (`.github/workflows/release.yml`), in the same commit; a workflow with this name that the project has already is left as it is. A name that devflow does not know is refused with the names that it knows, and nothing is written. Without `--tracker`, in a terminal, `init` asks for it; an empty answer, or no terminal, gives a project that is local only. The setting can be changed later in `.devflow/config.yml`.

While the project has no code, a commit that changes only `.devflow/config.yml`, alone or beside documents, needs no check command. A README, a licence, a changelog and what lies in a folder with a dot are no code here. The secret scanner reads the commit all the same. As soon as there is code, such a commit is checked like any other.

- **New project** (no repository, or no commits): makes the first commit with exactly these files, and the branches `main` and `develop`; `gh-pages` is empty with a history of its own. A file of devflow that exists already stops it.
- **Project with commits**: needs a clean working copy. Makes one commit on `kit/devflow-install`, to merge into `develop` by pull request, and adds the permanent branches that are missing. Your `.gitignore`, `AGENTS.md` and `CLAUDE.md` keep every line.
- Refuses a project that has devflow or a plan already. Never pushes. On failure it takes everything back.
- Every project runs its own copy of devflow in `.devflow/bin/` (ignored by git); `.devflow/version` names its version. The installed `devflow` hands every command except `help` and `--version` to that copy, and puts it back after a clone when the versions agree. Only a copy that devflow made counts: its hash is kept in `.git/devflow/program`.
- The git hooks lie in `.git/hooks`. A clone brings none; the first devflow command there switches them on. A hook of your own stays; devflow shows the lines to add. To give an install up, delete its branch and the hooks `pre-commit`, `commit-msg` and `pre-push`.

### `devflow status`

Shows the branch, the code fingerprint, the releases with their epics, the tasks of the open epic, whether the rights are enforced, and the next step. Works from any folder of the repository and changes nothing.

- The code fingerprint changes only with code; `docs/`, `AGENTS.md` and `CLAUDE.md` do not count. A `verified` task shows as `in_progress` again when its code no longer matches its proof.
- An epic that says `completed` while its branch is not merged into `develop` is reported.

### `devflow setup check`

Shows whether everything devflow needs is in place: the kit files, ignored files, references of `AGENTS.md`, git hooks, and, in a part for each agent tool that devflow knows, its hooks and its version. When `trackers:` names a host, it also says whether the release workflow of the host is there; `devflow migrate kit` writes a missing one, also when the rest of the kit is current. That line never changes the exit. It also names each entry of the list `run:` whose program devflow decides by its own rules, because that entry has no effect; this does not change the exit either. Then it runs every check command of the configuration once and shows which pass; a failing command shows its output and the others still run.

### `devflow setup <agent> [--remove]`

`<agent>` is the name of an agent tool that devflow knows (today `claude`, `codex` and `opencode`); another name is refused with the names that exist, and `devflow help` lists them. For `claude`, it writes the hooks of devflow into `.claude/settings.json` (`PreToolUse`, `PostToolUse`, `Stop`, `SessionStart`, `SessionEnd`), next to what the file holds already; a second run changes nothing. `--remove` takes only devflow's hooks out. A file that is not JSON is refused. Start a new Claude Code session afterwards. Claude Code 2.1.345 or later hands the model of the agent to the hook.

For `codex`, it writes the same five events into `.codex/hooks.json`, with the program found by `git rev-parse --show-toplevel` and the name `codex` at the end of each command, so the hook reads the events of Codex. Codex runs the hooks of a project only after the developer has reviewed and trusted them in `/hooks`, and a changed hook needs a new review; `setup check` and `status` say so, and that the hook at the end of a session has a short timeout. Codex cannot ask, so every ask is a block with the reason.

For `opencode`, it writes one fixed plugin file, `.opencode/plugins/devflow.js`, that hands the events before and after a tool to `devflow hook <event> opencode`; `--remove` takes the file away. A file there that devflow did not write is refused and never overwritten or removed. OpenCode loads the plugin by itself, so no trust step is needed, but it has no event for a stop or for the start and end of a session: the proof of a task is not asked at a stop and `session stop` is not run there. The plugin can only block, so an ask is a block with the reason; what OpenCode asks or allows stays with the `permissions` rules of the developer, which devflow does not write. `opencode.json`, `opencode.jsonc` and the plugin file are protected from the hand of the agent.

### `devflow session start` and `devflow session stop ["note"]`

`stop` writes `docs/session.md` (ignored by git, overwritten at every stop) so that a new session continues from one file: branch, open epic and task, what was done and what is left, where the work stopped, the state of the checks, what waits for the developer, and the next step as one command. A note is added at the end; a stop without a note keeps the notes of this session.

`start` reads the file, compares it with the real state, shows the differences (the real state wins), the notes, `devflow status` and the next step. Without a file the facts are rebuilt from git and the plan.

## Product and plan

### `devflow product start` and `devflow product check [--approved]`

`start` writes `docs/product.md` with a question for every part (user, problem, first release, out of scope, success measure, critical core); it never overwrites. `check` names every empty part. `check --approved` records `Status: accepted (<date>)` once the developer has approved a complete file.

### `devflow brainstorm`

One file per topic that must be thought through before planning.

- `brainstorm new <topic>` writes `docs/brainstorm/<date>-<topic>.md`.
- `brainstorm list` shows open topics with their open questions, and closed ones with their end.
- `brainstorm close <topic> planned E04, E05` or `brainstorm close <topic> dropped "<reason>"` writes the end. The epics must be in the plan, and no question may be open.

### `devflow plan new | show | check [--approved] | change [--approved "<reason>"]`

- `new` writes the first plan `docs/plan/plan.md` once the product is approved; `E01` is always the skeleton.
- `show` lists releases with epics, status and dependencies.
- `check` names every mistake in the plan and the documents it stands on: lines it does not understand, wrong or doubled IDs, missing goals or limits, missing or circular dependencies, coding standards without a decision record in force, changes of the approved plan without a log line, references that do not exist. `check --approved` records the approval.
- `change` (on a `docs/` branch) shows what differs from the plan on `develop`; `change --approved "<reason>"` writes it into `## Change log`. A completed or cancelled epic does not change any more.

## Epic

One epic is open at a time. Its branch is `epic/E03-<name>`; its files are in `docs/plan/E03-<name>/` (`epic.md`, `tasks.md`, `proofs/`).

### `devflow epic start <ID>` and `devflow epic start --approved [AI-<vendor>-<model>]`

`start` opens the epic: the plan on `develop` must be approved, the epics it depends on completed, and no other epic open. It makes the branch from `develop`, writes the frames of `epic.md` and `tasks.md`, and sets the epic to `in_progress`; the agent fills them in. `--approved` records the developer's approval of the tasks and criteria (`Status: accepted (<date>)`) and makes the plan of the epic the first commit; a branch that has commits its base does not have is refused. The base is `develop`, for a hotfix `main`, for a release fix `release/<version>`. With GitHub connected it opens the epic issue (`Issue: github#<n>`, otherwise `Issue: pending`).

For a hotfix, when the configuration has `raise_version:`, `--approved` then runs that command with the next patch number after the last tag and commits what it changed as `E<ID>: Raise the version to <number>`, a second commit after the plan, so that the hotfix has its number before its first line of code. When the project reports the number already, nothing runs, and a command that changes nothing makes no commit. When the version cannot be raised (the command fails or makes a commit itself, the project reports another number, or something else goes wrong), the approved plan stays committed, what the command changed is taken back, and the message says to raise the version by hand on the branch and commit it with the same subject. A release fix and a normal epic run no such command, and a hotfix without the key is approved as before.

### `devflow epic check`

Names every mistake in the documents of the open epic: missing goal, limits or criteria, wrong names, an epic criterion of a draft epic that has no ID `- E03-C1: <text>` (or `- E03-C1 [manual]: <text>`), the ID of another epic or of a task, an ID that stands twice, or the mark `[epic]` on it (an approved epic, or one without a status, that has no ID in any line passes as before; with one ID, every line needs one), a task name that gives no branch (no letter and no digit, or too long), doubled IDs, dependencies on missing tasks, circular dependencies, a criterion of a started task that differs from the approved one, a criterion of the approved epic that is gone, changed, relabelled or new (an epic approved without IDs has no such lock), an unapproved started task, a cancelled task without a reason.

### `devflow epic update [--cancel <task ID>] [--approved "<reason>"]`

The way to change the tasks of an open epic, and its criteria after the approval. The agent edits `tasks.md` or the criteria in `epic.md`; the command shows what differs from the approved tasks and epic criteria, and which proofs drop. `--approved` writes the date, the epic ID (when its criteria changed), the tasks and the reason into the change log of `epic.md`. A criterion of the epic that is gone, changed, relabelled or added needs this approval too. A changed criterion loses its tick and proof row. `--cancel` cancels a task. A completed or cancelled task does not change.

### `devflow epic review [clean | finding open|fixed|debt <what>]`

The required review of the whole epic, after the last task. Works on the checked-out epic branch, with every task closed and the cleanup done.

- Without arguments it shows what to read: `git diff <base>...HEAD`, the epic criteria, the out-of-scope list, the coding standards. The base is the branch the epic was cut from: `develop`, for a hotfix `main`, for a release fix `release/<version>`.
- `clean` records that nothing was found; `finding` records a finding. A finding ends as `fixed` or `debt` (a debt is added to `docs/plan/debts.md`).
- The note is `proofs/epic-review.md`, for the fingerprint of the code that was read. A review of older code is marked outdated. The code must be committed.

### `devflow epic verify`

The medium QA. Runs every configured check, the slow ones too, on a frozen [copy](#the-copies) of the committed content (kept between runs; `setup` runs first when the copy is new or its content changed since the last run). The tests of every criterion of the finished tasks run again; each `[epic]` criterion must turn green, also when only the functional, screen or end-to-end tests prove it. The criteria of the epic itself (`E28-C1`, in `epic.md`) get a row each, written `E28-C1 [epic]`, or `E28-C1 [manual]` for one that only the developer answers: green when a test with its ID passed and none failed, red when one failed, empty when none ran. A red or empty one stops the proof, and the message names its ID and the line that is missing. The lines of the checks are read for them also when every finished task has only manual criteria. An epic without IDs gets no such rows. After the first command that fails no other check runs. The setup has its line in the log and its row in the proof as every check has: `passed`, `failed` (then no check runs), or `not run: the copy is as it was` when the copy is set up already. The command of `coverage` gets the threshold and the files the epic changed against `develop` (see [coverage](#the-coverage-command)); its exit code alone decides.

Writes `proofs/epic.md`: the fingerprint, every criterion with its result, the verdict, and a demo part (how to switch to the branch, set it up with `setup:` when there is one, and build it, what was tried for each `[epic]` criterion and each criterion of the epic itself, what each check said, whether the review is complete). A `[manual]` criterion that the developer answered at its task carries that answer. A red result names the failures; each becomes a task of the epic (`epic update`) or is corrected.

**It runs in the background.** The command looks at the epic, starts a copy of devflow apart from the terminal and returns at once; closing the terminal does not end the run. What the run writes is in `.git/devflow/epic-verify.log`. `devflow status` says that the checks go on, and when they are done it says whether the epic is verified. The result names the code the run was for; `status` compares it with the code of now, and a result for older code is said to be that and never called a proof to commit. A second `epic verify` while one runs is refused. A run that was killed, or lost with the computer, writes no proof: `devflow status` says it stopped half way, and the next `epic verify` starts anew. The proof file is written only when the run reaches its end.

### `devflow epic accept` (developer)

Shows the demo, asks each `[manual]` criterion that is still open (those of the epic itself too; the answer goes into the proof, and anything but `yes` refuses), then asks whether the epic is accepted; only `yes` counts. Refuses an epic without a proof for this code, with a proof that is not green, or without a review for this code. The acceptance is written into the proof for the fingerprint; `epic verify` writes the proof anew and so takes it away when the code changed.

### `devflow epic close`

Merges the accepted epic into `develop` as one unit. Needs the epic branch checked out, everything committed, and a review, a proof and an acceptance that are all for this code; otherwise it names what to run again, in order.

1. `develop` is merged into the epic branch when it moved (a conflict is taken back and nothing changes). If that brings code, review, verify and accept are asked again.
2. `E03: Set the epic to completed` is the last commit of the epic and touches only `docs/plan/plan.md`.
3. With GitHub connected the branch is pushed, a pull request into `develop` is opened and merged with a merge commit, and `develop` here takes it over. Without GitHub the merge commit is made here; push `develop` afterwards.
4. The epic issue is closed and the epic branch is deleted, here and on the remote.

A close that stops after step 2 leaves an epic that says `completed` without its merge; `status` says so and the same command goes on without opening a second pull request.

### `devflow epic cancel [--approved "<reason>"]`

Without arguments it shows what the open epic made: merged tasks, open tasks, its branches and its issues. It changes nothing. When work is merged already, it says so: if that work should stay, do not cancel; cancel the remaining tasks with `epic update --cancel <task ID>` and close the epic normally with the smaller scope.

`--approved "<reason>"` records the developer's decision. It needs the epic branch checked out, everything committed, and a branch `develop`. The open tasks and the epic become `cancelled`, and the reason goes into the change log of `epic.md`. Merged tasks keep their status.

1. A branch `docs/<epic ID>-cancelled` is made from `develop`, and one commit on it holds the plan folder (`epic.md`, `tasks.md`) and the change of `plan.md`. The epic branch itself is never merged, so this branch is how the record of why reaches `develop`: push it and open a pull request. A commit that the hooks stop leaves everything as it was, and the same command goes on after what they say is done. A `docs/` branch with that name already is not overwritten.
2. With GitHub connected the open issues are closed as not planned.
3. With a remote, the `docs/` branch is pushed to it. Only then are branches deleted, here and on the remote: the epic branch, and the branch of a task of the epic when the epic branch holds all its commits. A task branch with commits that the epic branch does not have is kept and named. The last commit of the epic branch is printed, with the `git branch` command that brings it back. A branch that cannot be deleted is kept and named; the cancellation is recorded by then. When the push fails, **nothing is deleted**, here or on the remote, because the epic branch is the only copy of the code besides the remote; the report says what to do by hand (push the branch, then delete the branches nobody needs). Without a remote the branches are deleted here.

## Task

A task has the branch `feature/E03-T02-<name>`, made from the epic branch. The name comes from the heading of the task: `## T02 Card registration` gives `feature/E03-T02-card-registration`. Letters become lower case, letters of every language stay, and everything between that is no letter and no digit becomes one `-`. A task that was started keeps the branch that its status line names.

### `devflow task start <ID>`, `task block <reason>`, `task unblock`

`start` needs the approved tasks, no other open task, and every dependency completed; from then on its criteria are locked. With GitHub connected it opens the task issue (`issue: github#<n>`, otherwise `pending`). `block` sets the task to `blocked` with a reason; `unblock` takes both back. A blocked task still counts as the open one.

When `.devflow/config.yml` cannot be read, no task starts, and the message names the way over a `docs/<topic>` branch that corrects the file (a branch for documents may change the configuration then) and a pull request into `develop`.

### `devflow task verify`

Runs `format`, `lint`, `unused_imports`, `compile`, `build`, `tests`, `architecture` (and the checks that `when:` moves to `task` or `commit`) for a committed task and writes `proofs/T02.md`: per criterion the tests that carry its ID and their result, and the fingerprint. `[epic]` and `[manual]` criteria stay open. After the first command that fails no other check runs. Only when everything is green are the criteria ticked and the task `verified`.

### `devflow task review [clean | finding open|fixed|debt <what>]`

An optional review of one task; the note goes into its proof and is marked outdated when the code changes. Required for every task with `values: task_review: required`.

### `devflow task finish`

Merges the task into its epic branch as one commit, plus a second commit that records the status. It trusts neither hooks nor status and checks again: the proof is there, written by devflow on this computer, for exactly this code, every criterion green; the branch has the newest epic; no secret came in; every document named under `Documents:` changed or says why not (`README (no change: the command stays)`). `[manual]` criteria are asked in the terminal (developer). A failing step leaves both branches as they were.

With GitHub connected it pushes both branches, opens and merges a pull request (one commit bound to the pushed head), brings the commit here and closes the task issue; `pr:` then says `#12 (a1b2c3d)`. A failed GitHub step changes nothing here, and the same command goes on. Without GitHub the squash commit is made here (`pr: pending (local …)` with `trackers: github`, else `pr: local (…)`).

### `devflow task clean`

Lists, then deletes what the finished tasks left: their branches (here and on the remote) and the `temporary:` paths of the configuration. A branch with unmerged commits and a path outside the project are kept and named. No new task starts before the list is empty.

### `devflow task next`

Names what comes next: the open task, the cleanup, the first task that waits for no other, or that the epic is ready to close.

## Release

### `devflow release check [<version>]`
Reads the plan on `develop` and says whether the release can start. Without a version it takes the first release of the plan that has no tag `v<version>` yet.
- Lists every epic of the release that is neither completed nor cancelled; a closed epic is already merged into `develop`.
- Prints the must-have list of the release. No program can tell whether a point is met: the developer reads the list.
- Refuses a release with an empty must-have list. Exits 0 only when no epic is left and the list is not empty.
- Runs the command of `version:` in a clean copy of `develop` and stops when the version it prints is not the number of the release; it names both numbers. With `raise_version:` in the configuration another number is no reason to stop: it says that `release start` raises it. Without `version:` it prints that the version was not checked.

### `devflow release start <version> [AI-<vendor>-<model>]`
Cuts `release/<version>` from `develop` and checks it out, when `check` is clean. `develop` is free for the next epic; nothing new enters the release.
- The version is three numbers (`1.2.0`) and must be higher than every tag `v<number>.<number>.<number>`. The project owns its version file: devflow changes it only with the command of the project (`raise_version:`).
- Writes the release notes into `docs/releases/<version>.md`: for each completed epic of the release its goal and its epic criteria. A release fix that goes into the release later adds its own part at the end: `devflow fix ship` commits it on the fix branch, so the squash brings it in. The notes are the first commit on the release branch, with the message `Release <version>: Write the release notes`; an agent gives the tag of its model at the end. The agent need not read the commits that devflow makes here for secrets first; the secret scan still runs, and a finding takes the branch and the file back.
- A release branch takes no other direct commit: the `pre-commit` hook refuses it unless devflow writes it (it sets `DEVFLOW_COMMIT=1` for its own commits). Fixes come by the pull request of a fix epic (E13). The variable stops a mistake, and the hook of an agent tool blocks a command that sets it (in front of a command, by `export` or by `env`), so an agent cannot pass for devflow that way; a command that only names it, such as `grep`, is not blocked.
- With `raise_version:` it then runs that command on the release branch, with the number of the release, and commits what it changed as `Release <version>: Raise the version`. After that the project must report the number. When the command fails, makes a commit itself, or the project reports another number, `release start` says so and takes back the branch and every change of the files; files that git ignores, and a branch or a tag that the command made, stay. The hooks check this commit like every other: with code in it the quick checks run. When `develop` reports the number already, the command does not run.
- Without `raise_version:` it compares the version that the project reports on `develop` with the number first, as `check` does, and cuts no branch on a difference.
- Refuses a version that is not well formed or not higher than the last tag, a release that is not in the plan or not ready, a branch that exists already, notes of this version that are in `develop` already (devflow writes that file itself), and a working copy with changes.

### `devflow release verify`
The full QA on the release branch (the branch must be checked out, and everything committed). It runs on a frozen [copy](#the-copies) of the branch.
- First compares the version that the project reports (`version:`) with the number of the release, and stops on a difference.
- Runs `setup` first, every time. When it fails, no check runs and the QA is red (`setup failed`).
- Runs every check of `.devflow/config.yml`, none narrowed to what changed, and runs the secret scan over every file of every commit of the branch, also a secret that a later commit took out.
- Writes the proof into the git folder (`.git/devflow/release/<version>.md`), because the release branch takes no commit of its own. It holds the fingerprint of the code, each check with its result, the scan, and `Result: verified` or `Result: not verified: <what>`.
- A failed check names itself in the output and in the proof, and the checks after it do not run. Exits 0 only when every check and the scan are clean. What it finds is fixed by a fix epic (`devflow fix start <topic> --release <version>`), and the QA runs again after that pull request is merged.

### `devflow release package <version>`
Builds the compiled files of a release from its tag `v<version>`, which `devflow release ship` sets.
- Describes in `.devflow/config.yml`: `package:` with `name`, `files` (paths of the compiled files, separated by commas), and a build command for `macos_arm64` and `linux_x64`. `devflow setup check` reports a description with gaps, and refuses one it does not understand.
- Each target is built in a fresh copy of the tagged code, so nothing that is not committed gets in. `setup` runs in each copy before the build. The build must leave every listed file.
- Writes `<name>-<version>-<target>.tar.gz` with a `.sha256` file into `.git/devflow/release/<version>/`. The archive holds only the listed files, no source. Nothing is committed. The files keep the paths they are listed with, so a project that wants its program at the root of the archive lists it by its plain name. devflow does so: `files: devflow`, put there by `scripts/build-package.sh <target>` (the Linux build runs in Docker).

### `devflow release ship`
The developer ships the verified release, in a terminal of their own. An agent is refused: the command is always the developer's.
- Refuses unless the full QA (`devflow release verify`) is green for exactly the code of the release branch now, and the working copy is clean.
- Compares the reported version with the number of the release once more, before anything is pushed.
- Shows the release notes and asks `yes`; any other answer ships nothing.
- When `package:` is described and the host has a workflow for it (`github` has), it asks next whether the packages are built `here` or on the host; Enter is `here`. A project without `package:` is not asked. With `host`, nothing is built here: after the tag is pushed the release with its notes is made, the workflow is started, the run that this started is waited for, and the release must then hold the archive and the checksum file of every target. A run that failed, none that starts, a run that does not end, or a missing file stops the command with the reason, and the tag and the merge stay. Run `devflow release ship` again: it waits for its run when that still goes on, else it starts a new one, without a second tag or release. Any other run of the tag does not count. `DEVFLOW_RUN_WAIT=<seconds>` replaces the time that it looks for and waits for its run (30 and 1800 seconds).
- The packages come from one place: a pushed tag starts no build, and with `here` no run is started. When the host has a release for the tag that lacks a package, such as after a run that failed, `here` puts all packages that were built here into it. While a run that an earlier `ship` started still builds, `here` is refused, because the run would replace those packages.
- When `package:` is described, it first builds every target from the release commit in a clean copy and keeps nothing. A build that fails names its target and stops the command before anything is pushed, opened, merged or tagged.
- Needs the tracker `github`, a remote and a logged-in `gh`. It pushes the release branch, opens the pull request into `main`, merges it with a merge commit, sets the tag `v<version>` on that merge commit and pushes the tag.
- After the merge it sets the tag only when the merge commit has the content of the release commit, otherwise it stops before the tag. Then it builds the packages from the tag here (`devflow release package`) when `package:` is described, before the tag is pushed, so a package that cannot be built leaves no tag on the remote. Then it publishes the GitHub release with the notes and every package and checksum file, unless the host already has a complete release for the tag: that step is skipped and the command goes on.
- A step that is done is not repeated: the same command goes on after a failure. The release branch stays until `devflow release finish`.

### `devflow release finish`
The shipped release comes back into `develop`, and its branch goes. Run it on the release branch, with everything committed.
- Refuses until the release is shipped: the tag `v<version>` must stand on a commit that holds the branch.
- Merges the release into `develop` in a frozen copy first (a conflict stops it, and nothing is changed) and runs the checks of a task (format, lint, unused imports, compile, build, tests, architecture) on that result. A failed check names itself and nothing is opened on GitHub.
- Then pushes the branch, opens the pull request into `develop` and merges it with a merge commit, and brings `develop` here.
- Only after that merge it switches to `develop` and deletes the release branch here and on the remote. The tag stays. A release is called finished only then; after a failure the same command goes on, and what is done is not repeated.

## Install

The first install of devflow is one line, `curl -fsSL <address>/install.sh | sh`. The script `install.sh` is POSIX `sh` and needs `curl` and `tar`.

- Takes the package `devflow-<version>-<target>.tar.gz` of this platform from the latest GitHub release (`macos_arm64` for macOS on Apple processors, `linux_x64` for Linux on x86-64) and its `.sha256`, and checks the package against it. Any other system or processor stops it with a message that names them.
- Only after the check it puts `devflow` into `~/.devflow/bin` and a link to it into `~/.local/bin`. Every failure comes before that, so a failed install changes nothing. It refuses to take the place of a file in `~/.local/bin` that is not a link. Running it again replaces the program.
- Says when `~/.local/bin` is not on the `PATH`, and what to add. It never edits a file of the shell. On macOS it removes the quarantine mark of the program when there is one, so Gatekeeper does not block it.
- `DEVFLOW_HOME` changes the place of the program, `DEVFLOW_VERSION` the version, and `DEVFLOW_RELEASE_URL` the folder that holds the package files; the tests install from a local folder with them.

### `devflow update`

Brings the installed devflow to the newest release. It needs no project, changes none, and runs as the program of the devflow home also inside a project, not as the copy of that project.

- Finds the newest release by where `<repository>/releases/latest` leads, fetches the package of this platform and its `.sha256` with `curl`, checks the package, unpacks it in a folder of its own, and only then puts the new program in place of the old one in one step. Every failure comes before that, so a failed update leaves the installed program as it was.
- Says that the program is the newest release already, and changes nothing, when the release is not a higher version than the running one.
- Works only for the program that `install.sh` put in the devflow home (`~/.devflow/bin/devflow`): a program that runs from somewhere else, such as a build in `target/`, is refused with the reason. A checksum that does not match, a missing package, a release that cannot be found and a platform without a package are refused with their cause.
- `DEVFLOW_HOME`, `DEVFLOW_VERSION` and `DEVFLOW_RELEASE_URL` act as they do for `install.sh`. The command is the developer's. devflow has no skill of its own, so none is brought.

## Migrate

### `devflow migrate kit`

Renews the kit of a project that has devflow, with the newest devflow. It runs as the program of the devflow home, also inside a project, not as the copy of that project, and it is the developer's command.

- Reads the project on `develop` (the working copy may be on another branch), and renews what devflow wrote: `.devflow/version`, the part of devflow in `AGENTS.md` and `.gitignore`, the import line of each guide file of an agent tool, and the hooks of each agent tool whose hooks are in place. It puts the running program into `.devflow/bin` and switches the git hooks on.
- Writes the files that the host named in `trackers:` needs, when they are missing: for `github` the workflow `.github/workflows/release.yml`, which builds the packages of a release on GitHub. One that is still as an older devflow wrote it is renewed. One that the project changed stays as it is, and the command names it.
- Makes one commit, `Renew the kit`, on the branch `kit/devflow-update` that starts from `develop`, and stays on it. It names the pull request into `develop` that the developer merges by squash.
- The plan, everything under `docs/`, `.devflow/config.yml`, the rights and the project part of `AGENTS.md` and of `.gitignore` are the same before and after. A kit that is current says so, and makes no branch.
- Refuses, and changes nothing, a project without devflow on `develop` (it names `devflow init` and `devflow migrate all`), a project that a newer devflow wrote (it names `devflow update`), a working copy with changes, and a branch `kit/devflow-update` that exists. A failure while it writes takes the branch and the files back.

### `devflow migrate all`

For a project that is under way: it has a plan, issues or open branches, and no devflow. Without `--apply` it only shows what it would do, and changes nothing. It is the developer's command.

- Lists the obstacles first: changes that are not committed, a missing `develop`, and each branch with a name that devflow does not use, with whether `gh` knows an open pull request for it (a branch with one is not renamed; when `gh` cannot be asked, it says so).
- Then the plan files it found (`PLAN.md`, `ROADMAP.md`, `TODO.md` and the like in the root, in `docs/` and in `docs/plan/`, the folder `plan/` and `docs/plan/epics/`), the parts of an earlier kit that stay where they are (`.devflow/qa.conf`, `.devflow/workflow/` and the like, `docs/project-profile.md`, `docs/logs/`), the files of the kit on the branch `kit/devflow-install` (written, or given the part of devflow beside what they have), and the folders of an older layout that would move with `git mv`: `plan/` to `docs/plan/` and `logs/` to `docs/logs/`, each file whose new place is taken is named and not moved.
- Never deletes, overwrites or converts a plan file. The plan is converted by the agent with the developer's approval.
- With `--apply` it shows the same, asks `yes`, and only then writes; any other answer changes nothing. It asks a second time whether each plan file gets the line "kept as history" at its top; without a `yes` the plan files are not touched. The kit goes on the branch `kit/devflow-install` as `devflow init` makes it (the branches `develop` and `gh-pages` are made when missing). The files of `plan/` and `logs/` move with `git mv`, so their history stays, in one commit on the branch `docs/devflow-layout`, which starts from `develop`. When something fails, both branches are taken back and the project is as it was. When it works, it names the pushes and `devflow setup check` as next steps; the agent converts the plan afterwards, with the developer's approval.
- Refuses a project that has devflow (it names `migrate kit`), a folder outside a git repository, a repository without commits, and a project with no plan, no older layout and no obstacle (it names `init`).

## Fix

A fix epic is a small epic on one branch, `hotfix/E<ID>-<topic>`, with no task branches. It is open beside the open epic, one at a time.

The agent may run `fix start` and `fix verify`. `fix ship` and `fix finish` are the developer's, as `release ship` is; `devflow status` lists every open fix epic beside the open epic.

### `devflow fix start <topic>`

Opens a hotfix. Takes the next free epic ID from the plan on `develop`, cuts `hotfix/E<ID>-<topic>` from `main`, writes the frames of `epic.md` and `tasks.md`, and adds the epic to `plan.md` on that branch, in a release of its own: the next patch version after the last tag (for example `## Release 0.2.1: hotfix`), marked with `| fix: hotfix` on the status line.

- Works while another epic is open; that epic stays as it is.
- Refuses a second fix epic while a `hotfix/` branch exists, here or on the remote; a topic that is not a plain word (ASCII letters, digits and `-`); a project without a tag; a project without `main`; and a working copy with changes that are not committed.

### `devflow fix start <topic> --release <version>`

Opens a release fix, for the failures of the full QA. Reads the proof that `devflow release verify` wrote for `<version>`, cuts `hotfix/E<ID>-<topic>` from `release/<version>`, and writes one task that lists every failure of that proof, because they often have one cause. The epic goes into the release it fixes, at the end of its block, marked with `| fix: release`.

- The task has no criterion yet, and `devflow epic check` refuses it until it has one. A criterion names the cause, not the check that is red, and needs a test that carries its ID, or `[manual]`. When the failures have more than one cause, the task is split: one for each cause.
- After the approval (`devflow epic start --approved`) the work of a fix epic, also of a hotfix, is done on its own branch: the red test, the correction, a commit, `devflow fix verify`. It has no `task start`.
- Refuses a release with no release branch, with no proof, or with a proof that is green; and every case that `fix start <topic>` refuses, except the tag and `main`.

### `devflow fix verify`

Checks a fix epic on its branch, in the foreground. For a hotfix it first compares the version that the project reports (`version:`) with the next patch number after the last tag, and stops on a difference; `fix start` does not check it, because the fix epic gets its number when it is approved, with `raise_version:`, or the developer raises it by hand. Runs the checks of a task (not the medium QA of an epic) on a frozen copy, runs the tests of every criterion of every task (a fix epic has no task branches, so no task is ever finished), and writes the proof of the epic with the fingerprint of the code, as `devflow epic verify` does.

- The first check that fails, a red test and a criterion without a test are named; after a check that fails no other one runs.
- Then `devflow epic review` works on the fix branch for the same code. There is no acceptance step: the developer decides at the ship step.
- `devflow epic verify` refuses a fix epic, and `devflow fix verify` an ordinary one.

### `devflow fix ship [<version>]` (developer)

Ships a verified hotfix: `<version>` goes into `main` with its tag and its release. Only the developer, in a terminal of their own. Refused unless:

- the version is the next patch version after the last tag;
- the proof of `fix verify` is green for this code, and the review of the epic is complete for it;
- the tracker is `github`, there is a remote, and `gh` is logged in.

Then it writes the release notes (`docs/releases/<version>.md`, from the epic) as one commit by devflow, runs the full QA on this code (with the secret scan over the whole history) and writes its proof, and shows the notes and asks `yes`. After `yes` it asks where the packages are built (when `package:` is described), as `release ship` does, and then it takes the same two ways: here, with the packages tried first, built from the tag before the tag is pushed and attached to the release; or on the host, which builds them and whose files it checks. It pushes the branch, opens the pull request into `main` and merges it with a merge commit, and sets the tag on the merge. What is done is not repeated when it runs again, also with the version whose tag is already set.

For a **release fix** (`fix start --release`) it is `devflow fix ship` without a version: the fix goes into its release, and there is no tag, no packages and no full QA here, because `devflow release verify` runs the full QA again on the release branch. Refused unless the proof of `fix verify` is green for this code and the review is complete. After the answer `yes` it pushes the release branch when the remote does not have it yet (the question says so), and the fix branch, opens the pull request into `release/<version>` and merges it with one squash commit. Then it moves the release branch here, writes `completed` for the epic into its plan (one commit by devflow, pushed), closes the issue of the epic, deletes the fix branch here and on the remote, and says to run `devflow release verify` again. What is done is not repeated when it runs again.

### `devflow fix finish`

Takes a shipped hotfix back into `develop`. Run on the hotfix branch, after `devflow fix ship <version>`; refused while the tag of the version is not on a commit that holds the branch.

- Writes `completed` for the epic into the plan of the branch, as one commit by devflow. Its commits carry the `AI-` and `Co-Authored-By` lines of the branch; an agent on a branch without an `AI-` line is refused before anything is changed. A commit that fails leaves the plan as it was.
- When the plan of the branch and the plan of `develop` both changed so that git cannot merge them, it merges `develop` into the branch with the plan of `develop` plus the release of the hotfix; a conflict in any other file is named and nothing is changed.
- Runs the checks of a task on the result of the merge into `develop`; a red check stops it before anything is pushed.
- Pushes the branch, opens the pull request into `develop` and merges it with a merge commit, and closes the issue of the epic with that merge.
- Deletes the branch here and on the remote only after the merge. The tag stays. What is done is not repeated when it runs again.

## GitHub

A project is carried to GitHub only when `.devflow/config.yml` has `trackers: github`. devflow starts `gh` with an argument list, keeps no token and sends nothing itself. The local files stay the source.

### `scripts/github-proof.sh <owner/repo>`

Tries the `gh` write commands of devflow against a real GitHub, with the same arguments as `src/adapters/github.rs`: a pull request merged with `--squash` (one parent, as `task finish`) and with `--merge` (two parents, as `epic close`), an issue closed, and an issue closed as not planned (as `epic cancel`). It checks what GitHub did after each step and stops at the first difference.

Use a private repository made for it, and delete it afterwards (`gh repo delete <owner/repo> --yes`). The script refuses a repository that is not private, one that cannot be read, and any repository this project pushes to.

### `devflow sync status`

Says whether GitHub is connected: *local only* (no tracker or no remote), *offline* (`gh` missing, not logged in, or no answer; work goes on here and what needs GitHub is recorded as pending), or *connected*. For a project with a tracker it also shows what waits and where the plan and GitHub differ (an issue closed by hand, a pull request merged on GitHub). Differences are only shown, never taken over. An open fix epic is named with its branch; `fix ship` carries it, so what waits for it is not listed. It changes nothing.

### `devflow sync push [AI-<vendor>-<model>]`

Run on the epic branch, connected. In order: stops if the remote moved; opens `pending` issues; pushes branches the remote lacks; closes the open issue of every task that the plan says is completed, whatever its `pr:` says (`pending (local …)`, `local (…)` or a pull request), and leaves an issue that is closed already alone; writes the numbers back as one commit that touches only the plan folder. A failing step stops the rest, what is done stays done, and the same command goes on.

## Agent rights and hooks

Everything that belongs to one agent tool (its hook events, its answers, its files, its version) lies in the adapter of that tool; the rules of devflow know the tools only through the contract of an adapter (decision record 0009). Claude Code, Codex and OpenCode are the adapters so far, and `setup claude`, `setup codex` and `setup opencode` go through them.

### `devflow rights show | grant <right> | revoke <right>`

Rights are what the developer lets the agent do without asking. A right belongs to a kind of step, not a tool: `issue` (`open`, `update`, `close`), `pull-request` (`open`, `update`, `close`, `merge`), `git` (`commit`, `push`, `pull`), `cleanup` (`delete`). `grant git` or `grant git:push` grants a group or one right (developer, typed `yes`). The rights are in `.git/devflow/rights`: not committed, not shared.

`show` also lists what no right opens: the steps that are always the developer's (tags, releases, merging into `main` and `gh-pages`, approving tasks, accepting, closing or cancelling an epic, manual criteria, plan changes, check commands, releasing a secret finding, the rights) and those always blocked (force push, direct commits and pushes to `main`, `develop`, `gh-pages`, a `git merge`, `rebase`, `reset`, `cherry-pick`, `revert` or `am` run on one of them, a `git pull` there that names another branch, any command that points one of them at another commit (`update-ref`, `branch -f`, `checkout -B`, `switch -C`, `fetch <remote> <ref>:develop`), skipped hooks, hand edits of rights, proofs, locked criteria, the kit and the hooks).

### The hooks of Claude Code

`devflow hook <event>` is called by Claude Code, not by you. Every answer is in the format of Claude Code and never fails a session.

- **`pre-tool-use`** decides every tool. A step that needs a proof (push, pull request, `task finish`) is **stopped** without it, naming the missing check. What is always blocked is **denied**; what is always the developer's is **asked**; a granted right lets a step **pass**; a missing right makes the agent **ask**. Commands that cannot be taken apart (`$(...)`, backticks, `$VAR`, here documents, pipes into a shell, unknown programs), unknown tools and unreadable events are asked, never allowed. The one question that the configuration lifts is the one for an unknown program: a command that is, word for word, the whole command of a check, or whose words begin with the words of an entry of `run:`, is allowed. Words are whole words: `acme testing` and `acme test:e2e` do not match the entry `acme test`. A chained command is judged part by part, and a chained check command is lifted only as the whole line. A part is never matched when a variable stands in front of it (`X=y acme test`) or is set in another part of the line (`X=y; acme test`), when a wrapper does (`env`, `sudo`, `time`, `nohup`, `sh -c`), when it runs in the background (`&`), when a word has `*`, `?`, `[` or a leading `~`, or when the first word has a folder (`./acme test`); an entry with a quote, a backslash or one of those signs never matches; an entry that is a shell or a wrapper alone (`sh`, `env`) lifts no more than a script file (`sh scripts/a.sh`). Every refusal, every step of the developer, every step that needs a right or a proof, the rules for `git`, `devflow` and the hosts, and the programs that change files (`rm`, `sed -i`, `mv`) stay as they are, also with an entry such as `git`. With a configuration that cannot be read nothing is lifted. Codex and OpenCode cannot ask, so a lifted command runs there and the rest is refused. Starting another agent is denied. It also writes the model name to `.git/devflow/agent/<session id>` for the commit tag.
- **Blocked ways round:** switching git hooks off (`git -c core.hooksPath=…`, `git config core.hooksPath`, `GIT_CONFIG_*`), another writing `git config` (asked), entering a permanent branch and committing or pushing in one command line, `git push` of `HEAD` on a permanent branch, and redirections into files that a command writes (denied) or whose content decides (asked). Every form of a redirection that writes counts: `>`, `>>`, `>|`, `>&`, `&>`, `<>`, also with a number in front; a copy of a descriptor (`2>&1`, `>&-`) has no file. The file is read from the folder that a `cd` in front leads to; `cd` may fail, so the folder before it counts too, and a folder that is not known (`cd`, `cd -`, `cd ~`) or a file name with a pattern (`*`, `?`, `[`) is asked. Letters are compared without their case, a path above the start can lead back into the project, and `/dev/` counts only after the path is cleaned. `touch` and `mkdir` of such a file are refused as a redirection into it is. A program of the list of harmless ones is asked when an option or an argument writes a file or starts a program (`sort -o` and `--compress-program`, `uniq IN OUT`, `tree -o` and `-R`, `rg --pre` and `--hostname-bin`, `file -C`, `date -s`), when a variable in front of it can change what it runs (only `LC_*`, `LANG`, `LANGUAGE`, `TZ`, `NO_COLOR`, `COLUMNS`, `LINES` and `TERM` are plain), and for `sed`, `awk` and `find` when their program can write or run something (`w`, `W`, `e` and the flags `w` and `e` of `s`, `-i`, `-f`; `print >`, `print |`, `cmd | getline`, `system`, an option other than `-F` and `-v`; `-fprint`, `-fprint0`, `-fprintf`, `-fls`, `-ok`, `-okdir`, `-exec`, `-execdir`, `-delete`). A use that only reads passes as before.
- **File edits** (`Edit`, `Write`, `MultiEdit`) are judged by file and content. *Denied*: proofs, the status, issue, branch and pull request of a task, locked criteria, `.devflow/` except the configuration, `CLAUDE.md`, the devflow part of `AGENTS.md` and `.gitignore`, git hooks, `.git/devflow/`, `.claude/settings.json`. *Asked*: changing or removing a command of `.devflow/config.yml`, changing the list `run`, marking a check not applicable, changing a value, the approved coding standards, the project part of `AGENTS.md`. Everything else is left alone.
- **`session-start`** runs `session start` and hands its text to the agent; **`session-end`** runs `session stop` when the agent did not; **`post-tool-use`** names the next step after a pull request, `task finish` or `sync push`; **`stop`** tells the agent once when the task of the branch has work but no valid proof.

## Git hooks and secrets

### `devflow hook pre-commit | commit-msg | pre-push`

Called by git.

- **Branches:** every commit and merge on `main`, `develop` and `gh-pages` is stopped; on an epic branch only `docs/plan/` and a merge of `develop` pass; a `docs/` branch takes documents only: files under `docs/`, Markdown files, `.gitignore` and the list of released false alarms (`.devflow/allowed-secrets`), and `.devflow/config.yml` too while `develop` has no code of the project or its configuration cannot be read; the same rule stops a push of a `docs/` branch whose changes against `develop` hold other files, and the message names them and sends the code to an epic; a staged file that `.gitignore` names is stopped everywhere.
- **Messages:** on a task branch `E03-T02: …`, on an epic or fix branch `E03: …`; `docs/`, `pages/`, `kit/`, `release/` branches and merges need no ID. A commit of the AI agent names its model on its own line, such as `AI-Anthropic-claude-opus-5-5`.
- **Checks:** `format`, `lint`, `unused_imports`, `compile` (and the checks that `when:` moves to `commit`; one that it moves later does not run) on the staged files (given as `"$@"`; in a [copy](#the-copies) when other changes exist). A commit of documents only runs none.
- **Push:**

  | Branch | What a push needs |
  |---|---|
  | `main`, `develop`, `gh-pages` | Refused, also forced and deletion. Only the first push is accepted. |
  | `feature/`, `hotfix/` | The secret scan and the task-level checks; not repeated when the commit holds a green proof for exactly this code. |
  | `docs/` | The secret scan, `plan check`, and documents only against `develop`. |
  | `pages/`, `kit/`, `epic/`, `release/` | The secret scan. |
  | other | Refused, with the command that renames the branch. |

  The scan reads every new commit, tags included.

### `devflow secrets scan | review | allow`

`scan` reads the whole staged content, code and documents alike: tokens of known services, private keys, secret files, passwords in addresses, values with telling names, random-looking text of 24 characters or more, card numbers, IBANs and private email addresses. A finding names file, line, column, kind and at most four characters; the secret is never shown. `${VAR}` references and examples such as `changeme` are no findings. It misses plain-word passwords and some random keys.

`review` is how the agent reads its own staged changes before it commits (`secrets review`, then `secrets review <id> clean` or `finding "<file>:<line> <what>"`); the record holds for exactly this staged content. A commit made by hand needs no reading, and neither does one that devflow makes itself (the notes of a release).

`allow <file>:<line>:<col> "<reason>"` releases a false alarm (developer); it is written to `.devflow/allowed-secrets` and staged. `allow review "<reason>"` releases a finding of the agent for what is staged now.

## Configuration

`.devflow/config.yml` takes plain values only; a command that needs quotes goes into a script.

```yaml
setup: npm ci                 # optional, brings what the project needs into a copy
checks:
  lint: npx eslint .
  tests: npm test              # writes a line for each test
  coverage: sh scripts/coverage.sh {threshold} {changed_files}
not_applicable:
  screen: a command-line tool has no screens
temporary:
  - tmp/                      # what `task clean` may delete
trackers: github
version: sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1   # prints the version of the project
raise_version: sh scripts/raise-version.sh {version}   # raises it; release start runs it
run:                          # programs that the agent runs without a question
  - ls
  - make test
when:
  lint: epic                  # the first stage of a check: commit, task or epic
values:
  coverage_threshold: 80
  task_review: required
```

The checks are `format`, `lint`, `unused_imports`, `compile`, `build`, `tests`, `architecture`, `functional`, `screen`, `end_to_end`, `coverage`, `dependency_scan`. Every check needs a command or a reason under `not_applicable`. A command that does nothing counts as no command: `true`, `:`, `exit`, `exit 0`, or one `echo` or `printf` without `;`, `&`, `|`, `<`, `>`, `$`, a backtick, a bracket or a line break. `setup check`, the verify commands and the hooks of a commit and a push then say that it does nothing and name `not_applicable`, and no green row is written; `true && cargo test` is a command. A write of an agent that sets a check to such a command is blocked, and one that fills in a check command, `setup:` or `version:` for the first time is asked once, as the first `raise_version:` is.

`setup` runs in the frozen copies before their commands: in the copy of a commit when it is new or when a check fails, in the copy of `epic verify` and `fix verify` when its content changed, and every time for the full QA, for packages (here and on the host) and for the merges that `release finish` and `fix finish` try. The command of `version` runs without it, so it should need nothing that `setup` installs.

`version` is one command that prints the version of the project. `release check`, `release start`, `release verify`, `release ship` (and `fix ship` through the full QA) and `fix verify` for a hotfix compare it with the version number that they are asked for, in a clean copy of the commit that is meant, and stop with both numbers when they differ. A command that fails or prints nothing stops them too, and names itself. Without the key nothing is compared and the command says so: `The version of the project was not checked: name the command that prints it in .devflow/config.yml with `version: <command>`.`

`raise_version` is one command that raises the version of the project, with `{version}` in the place of the number, for example `raise_version: npm version {version} --no-git-tag-version` or `raise_version: sh scripts/raise-version.sh {version}`. devflow runs it in the working copy and commits what it changed, so the command only changes files and makes no commit or tag itself: `release start` runs it on the release branch with the number of the release, and `epic start --approved` runs it on the branch of a hotfix with the next patch number. Without `{version}` it is refused. devflow brings no such command: the project knows where its version is. Because devflow runs it by itself, every change of this line by an agent is asked to the developer; a change of a script that it calls is not. Without the key the developer raises the version by hand, before the release or on the hotfix branch.

`run` is a list of commands below the key, one in each line. Each entry is a program and its words, and it matches a command of the agent as a prefix by words: `make test` matches `make test` and `make test -j4`, not `make testing`, and `ls` matches every `ls`. An entry with `;`, `&`, `|`, `$`, a backtick, a bracket, a brace, `<`, `>`, a comment sign, a line break, a variable in front or no words is refused with its line, and never cut down to a good one. The list is read from the working copy of the project. Only the developer changes it: every write of `.devflow/config.yml` that adds, changes or takes away an entry, or that creates the file with one, is asked to the developer, and a write that leaves the list as it is is not. `devflow init` writes the key empty, with a comment. A project without the key has an empty list. An entry lets the agent run the command without a question. The programs that devflow decides by its own rules (`git`, `devflow` and the program of a host) stay with those rules, so an entry for one of them has no effect, and `devflow setup check` names it. A configuration that cannot be read lifts nothing: the question for an unknown program then adds the file, line and reason of the error, and the question for a write of `.devflow/config.yml` that cannot be read names the line and the reason, and says whether the old text, the new text or both cannot be read. A tool that cannot ask (Codex, OpenCode) still blocks.

`when` names the first stage in which a check runs: `commit`, `task` or `epic`. The check runs in every later stage too: one moved to `commit` runs at every commit, at `task verify`, at the push and at `epic verify`; one moved to `epic` runs at none of the stages before it. A check that `when` does not name keeps its place: `format`, `lint`, `unused_imports` and `compile` start at the commit, `build`, `tests` and `architecture` at the task, the others at the epic. `epic verify`, `release verify` and `fix ship` (through the full QA) run every configured check, whatever `when` says. `tests` proves the criteria of a task, so a stage later than `task` is refused. A functional, screen or end-to-end check that `when` moves to `task` runs in `task verify` and `fix verify`, and the lines it writes prove the criteria of the task. An unknown check or stage is refused with its line. Every change of `when` by an agent is asked to the developer, also in a new file; a write that leaves it as it is is not asked for it. The commit of documents only runs no check, whatever `when` says.

### The copies

Checks and packages run in copies of the project, so nothing that is only in the working copy takes part. They lie outside the project, in `~/.devflow/copies/<project>-<number>/`, one for each use (`staged`, `epic`, `release`, ...); `DEVFLOW_HOME` moves them with the installed program. A tool that looks for installed packages in the folders above does not reach those of the working copy: what a check needs is brought by `setup`.

- Every project and every worktree has a folder of its own there. The copies are used again; `git worktree list` shows them.
- The copies that an older devflow made in the git folder are removed when the next copy is needed. The proofs and packages of the releases stay in the git folder.
- The copies of a project that was deleted or moved stay behind. `~/.devflow/copies/` can be deleted at any time; a copy that is needed is made again.

## Criteria and proofs

A test proves a criterion when its name carries the ID, such as `e03_t02_c1_refuses_an_invalid_card` or `E03-T02-C1: refuses an invalid card`. The commands of `tests`, `functional`, `screen` and `end_to_end` say what each test did, with one line for each test at the start of a line of their output; every other line is left alone:

```
passed e03_t02_c1_refuses_an_invalid_card
failed E03-T02-C2: shows the card
skipped e03_t02_c3_prints_the_card
```

A criterion is green when a test with its ID passed and none failed, in all checks that ran; red when one failed; empty when none ran. A skipped test counts as not run. An empty criterion is refused with its ID and the line that is missing.

A command that ends with an error refuses the step, whatever its lines say, and the checks after it are shown as `not run`.

devflow reads no other format: no output of a test tool and no report. A command that prints another format is wrapped by a script that writes the lines. A configuration that still has `results:` is refused with its line.

### The coverage command

The command of `coverage` gets two places. `{threshold}` is the number of `values: coverage_threshold` (80 by default). `{changed_files}` is the list of changed code files, each one a single word whatever its name holds: a space, a quote, `$` or a line break. A name that starts with `-` is led by `./`, so that it is no option. The place stands alone, without quotes around it; anything else is refused with its line. The command decides alone: its exit code is the verdict, and devflow reads no coverage number.

The files are those that are staged (a commit), that the task changed against its epic (`task verify`), that the work changed against `develop` (`epic verify`, `fix verify`), and that changed since the last release (`release verify`; all files when there was no release). A deleted file is not named. `setup check` and the checks of a merge know no files, so the place is empty there; it is empty too when no code changed. The command must pass then. This repository proves it with `scripts/coverage.sh`.

Proofs are written only by devflow, are valid for the exact code they ran on, and are sealed in `.git/devflow/proofs`; a hand-edited proof is not trusted.
