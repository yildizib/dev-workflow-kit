# devflow

devflow is a workflow tool for solo developers who build a product with an AI coding agent. It takes the work from an idea to a released product in fixed stages, and scripts and git hooks check every step.

> **Status: early development.** Of what is described below, only `devflow init`, `devflow status`, `devflow setup check`, `devflow product`, `devflow brainstorm`, `devflow plan`, `devflow epic start`, `devflow epic check`, `devflow epic update`, `devflow task start`, `block`, `unblock`, `verify`, `review`, `finish`, `clean` and `next`, and `devflow secrets` work yet. The full design is in [docs/devflow-product-plan.md](docs/devflow-product-plan.md).

## The problem

A solo developer is product owner, architect, developer, reviewer and release manager at once. The agent writes the code, but nobody else checks it.

| Problem | What devflow does |
|---|---|
| "Done" means the agent said so | Every acceptance criterion has an ID and is linked to a test result. A script writes the proof, and the proof is valid only for the exact code it ran on. |
| Heavy tests on every change waste time, and skipping them is risky | Checks grow with the step: light QA for a task, medium for an epic, full for a release. |
| The plan drifts away from the code | The plan is Markdown in the repository. Commands write the statuses, and the criteria of a started task change only with your approval. |
| You are interrupted for every push and pull request | You grant rights once. The agent takes a granted step without asking, but only when the proof for it is complete. |
| Secrets end up in commits | Every commit is scanned, code and documents alike. The agent also reads its own changes before it commits. |
| A new session starts from zero | One file records what was done, what is left and the next step. |

## How it works

You decide at a few fixed moments. Between them the agent works alone, and each step opens only when the one before it is proven.

1. **Define.** The agent questions you about the idea and writes the product document. You approve it.
2. **Plan.** Open topics are settled in a brainstorm, then become releases and epics. You approve the plan.
3. **Build.** One epic is open at a time. You approve its tasks once; the agent then takes each one through commit, verify, push, pull request and cleanup.
4. **Close the epic.** The agent reviews the whole epic, and the medium QA runs in the background. You try the demo and accept it.
5. **Release.** The full QA runs on the release branch. You decide whether to ship.

Bugs and new ideas go back into the plan. An urgent bug in a released version takes a shorter hotfix path, which still needs the full QA.

## Quality levels

| Level | Runs before | What it checks |
|---|---|---|
| Commit | every commit | format, lint, compile and secrets, on the staged files only |
| Task: light QA | the merge into the epic branch | the build, the affected tests, the architecture rules |
| Epic: medium QA | the merge into `develop` | everything the epic changed, with functional and screen tests, 80% coverage on changed code, and a dependency scan |
| Release: full QA | every merge into `main` | the whole product |

A check that already has a valid proof for the same code does not run again.

## Branches

devflow follows git flow. Tasks merge into the epic branch, epics into `develop`, and releases into `main`. Git hooks block direct commits to `main`, `develop` and `gh-pages`.

## What it works with

- **Agents:** Claude Code first; Codex and OpenCode later. Rights are enforced only where devflow has an adapter for the agent. The quality checks in the git hooks apply everywhere.
- **Trackers:** local files and GitHub first; GitLab and Jira later. The local files are always the source, and work continues offline or without a remote.
- **Languages:** any, because each project configures its own build, test and lint commands.

## Build from source

You need a current stable Rust on macOS or Linux. There are no other dependencies.

```
cargo build --release
./target/release/devflow --version
```

## Commands

`devflow init` sets devflow up in a project. It writes the configuration, a `.gitignore`, `AGENTS.md`, `CLAUDE.md` and the folders for documents, switches the git hooks on, and names the next steps.

- **A new project** (no repository yet, or no commits): it makes the first commit, with exactly these files, and the branches `main` and `develop` from it. `gh-pages` is empty and has a history of its own, because it holds only published pages. You are on `develop` afterwards. A file of devflow that exists already stops it.
- **A project with commits**: it needs a working copy without changes. It makes one commit on the branch `kit/devflow-install`, which you merge into `develop` with a pull request, and adds the permanent branches that are missing, `gh-pages` as an empty one. Your `.gitignore`, `AGENTS.md` and `CLAUDE.md` keep every line; devflow only adds its own part.

Every project runs its own devflow. `init` puts a copy of the program into `.devflow/bin/`, which git ignores, and `.devflow/version` names its version. The installed `devflow` hands every command except `help` and `--version` over to this copy. When the copy is missing, for example after a clone, the installed program puts it back if it has the named version, and refuses otherwise. Worktrees use the copy of the main working copy.

Only a copy that devflow made itself runs. devflow notes its hash in the git folder (`.git/devflow/program`), where a clone or a pull brings nothing. The commands and the git hooks compare it, and a program that came with the repository counts as missing.

A project that has devflow or a plan in `docs/plan/plan.md` already is refused. `init` never pushes. When it cannot finish, it takes everything back.

The git hooks lie in `.git/hooks`, so they work on every branch and in every worktree. git brings no hooks with a clone: the first devflow command there, such as `devflow status`, switches them on, and until then nothing is checked. A hook that your project has already stays as it is, and so does a folder that `core.hooksPath` names. devflow tells you about them and shows the lines to add, with which your hook calls devflow first and then goes on. To give an install up, delete its branch and the hooks `pre-commit`, `commit-msg` and `pre-push` in `.git/hooks`.

`devflow status` shows where the project stands: the branch, the releases with their epics, and the tasks of the open epic. `Code` is the fingerprint of the last commit: it stays the same until the code changes, and changes under `docs/`, in `AGENTS.md` or in `CLAUDE.md` do not count. Changes of the code that are not committed yet are named below it. A task that is `verified` is shown as `in_progress` again when the code of its branch is no longer the code of its proof. The command works from any folder of the repository and changes nothing. It reads the plan from `docs/plan/plan.md` and the tasks from `docs/plan/<epic>/tasks.md`; a line it does not understand is reported with file and line.

```
Repository: /home/me/shop
Branch: feature/E02-T02-card-form

Release 0.1.0: first sale
  E01 skeleton  completed
  E02 payment   in_progress

Tasks of E02 payment
  T01 card-storage  completed
  T02 card-form     in_progress
```

`devflow product start` writes `docs/product.md` with a question for every part: user, problem, first release, out of scope, success measure and critical core. It never overwrites a file that exists. The agent asks you the questions and writes your answers below them.

`devflow product check` names every part that is still empty. When you have approved a complete file, the agent records it with `devflow product check --approved`: `Status: draft` becomes `Status: accepted (<date>)`. devflow cannot see who said yes, so check that line in the pull request.

`devflow brainstorm` keeps one file for every topic that has to be thought through before it is planned:

- `devflow brainstorm new card-payment` writes `docs/brainstorm/<date>-card-payment.md` with its parts: question, what we know, options, open questions, direction and rough tasks.
- `devflow brainstorm list` shows the open topics with the number of their open questions, and the closed ones with their end.
- `devflow brainstorm close card-payment planned E04, E05` or `devflow brainstorm close card-payment dropped "the bank does not offer it"` writes the end into the file. The epics must be in the plan, and no question may be open: an answered one is marked with `- [x]` or leaves the list.

`devflow plan new` writes the first plan, `docs/plan/plan.md`, once you have approved the product. It has one release, whose first epic `E01` is always the skeleton: one thin flow from end to end, and the check commands of the project. `devflow plan show` lists the releases with their epics, status and dependencies.

An approved plan changes only with a record. Change `docs/plan/plan.md` on a `docs/` branch; then `devflow plan change` shows what differs from the plan on `develop` and which epics wait for it. When you have approved the change, `devflow plan change --approved "<reason>"` writes it into the `## Change log` with its date. An epic that is completed or cancelled does not change any more. A changed note (`Notes:`) needs no record.

`devflow plan check` looks for mistakes in the plan, `docs/plan/plan.md`, and in the documents it stands on. It names all of them with file and line in one run:

- a line it does not understand, a wrong ID, name or status, and an ID that is used twice
- an epic without its goal (`Goal:`) or its limits (`Out of scope:`), and a release without its list `Must have:`
- a plan without `Status: draft` or `Status: accepted (<date>)`
- a dependency on an epic that is not in the plan, or epics that wait for each other: `E02 -> E04 -> E03 -> E02`
- coding standards (`docs/coding-standards.md`) that name no decision record, or one that is missing or not in force. They name them like this: `Based on the decision records 0001 and 0002.` A record is the file `docs/architecture/adr/0001-<name>.md` with the line `Status: accepted (<date>)`
- a change of an approved plan that no new line under `## Change log` names, and every change of a completed or cancelled epic
- an approved plan that is no longer there
- a file or folder that `AGENTS.md` refers to and that does not exist

A document that is not written yet is no mistake; the command says so and goes on. When you have approved a plan without mistakes, the agent records it with `devflow plan check --approved`.

`devflow epic start E03` opens an epic. The plan on `develop` must be approved, every epic it depends on completed there, and no other epic open. It makes the branch `epic/E03-<name>` from `develop`, writes the frames of `epic.md` and `tasks.md`, and sets the epic to `in_progress`; the agent fills them in. When you have approved the tasks and their criteria, `devflow epic start --approved` records it in `epic.md` as `Status: accepted (<date>)` and makes the plan of the epic the first commit on its branch. It is refused while `devflow epic check` finds a mistake. With GitHub connected (`devflow sync status`) the same command opens the issue of the epic, with its goal, limits and criteria, and writes `Issue: github#<number>` into `epic.md`; this happens when you have approved the plan, because the criteria are final then, and the line is part of the first commit. Without a connection the line says `Issue: pending`. An epic that has an issue line keeps it. The git hooks check this commit too: an agent adds the name of its model, `devflow epic start --approved AI-<vendor>-<model>`, and reads the changes with `devflow secrets review` when the hook asks for it.

`devflow epic check` looks for mistakes in the open epic, in its folder `docs/plan/<epic>/`:

- an `epic.md` without `Goal:`, `Out of scope:` or a point under `## Epic criteria`, and a heading or a folder with another name than the plan gives the epic
- a task without `Goal:`, `Out of scope:`, `Documents:` (`none` when it changes none) or a criterion, and a criterion that belongs to another task
- an ID that is used twice, a dependency on a task that is not in the epic, and tasks that wait for each other
- a criterion of a started task that is not as you approved it: changed, removed, added, or with another mark (`[epic]`, `[manual]`)
- a started task that you never approved, and a cancelled one without a reason

`devflow epic update` is the way to change the tasks of an open epic. The agent changes `tasks.md`, and the command shows what differs from the tasks you approved, which proofs drop, and which tasks wait. When you approve it, `devflow epic update --approved <reason>` writes the date, the tasks and the reason under `## Change log` in `epic.md`. A changed criterion loses its tick and its row in the proof; the others keep theirs, and the task is verified again. `devflow epic update --cancel E03-T04 --approved <reason>` cancels a task, on the branch of the epic. A completed or cancelled task does not change any more.

`devflow task start E03-T02` opens a task: its branch `feature/E03-T02-<name>` from the branch of the epic, and its status `in_progress`. The tasks of the epic must be approved, no other task open, and every task it depends on completed. From then on its criteria are locked. When it cannot go on, `devflow task block <reason>` sets it to `blocked` and writes the reason under its status; `devflow task unblock` takes both back. A blocked task still counts as the open one. With GitHub connected (`devflow sync status`) the command also opens the issue of the task, with its goal and criteria, and writes `github#<number>` into the `issue:` field of `tasks.md`; the file is part of the first commit. Without a connection, or when the issue cannot be opened, the task starts all the same and the field says `pending`. A task that has an issue, or has it pending, is never given another.

`devflow task verify` checks the task of this branch when its code is committed. It runs the checks `format`, `lint`, `unused_imports`, `compile`, `build`, `tests` and `architecture`, and writes the proof `docs/plan/<epic>/proofs/T02.md`: for each criterion the tests that carry its ID and their result, and the fingerprint of the code. Criteria marked `[epic]` or `[manual]` stay open there. Only when every check and every other criterion is green are the criteria ticked and the task `verified`; otherwise the command names what is red or empty and the task stays `in_progress`. When the code changes while it runs, nothing is written.

A review of the task is optional. `devflow task review` shows the agent what to read and against what. `devflow task review clean` records that nothing was found, and `devflow task review finding open|fixed|debt <what>` records a finding. Both go as a note into the proof, with the fingerprint of the code that was read; when the code changes, the note says that it is outdated. A finding ends as `fixed` or as a `debt`, which is also written into `docs/plan/debts.md`. A project that wants a review for every task says so in `.devflow/config.yml`:

```yaml
values:
  task_review: required
```

`devflow task finish` merges the task into the branch of its epic. It trusts neither the hooks nor the status and looks again: the proof is there, was written by devflow on this computer, and is for exactly this code; every criterion is green; the branch has the newest state of the epic; no secret came in; and every document that the task names under `Documents:` is changed, or says why not: `README (no change: the command stays)`. The `[manual]` criteria are asked in the terminal, and only you can answer them: a command of the agent is refused. Then the whole task becomes one commit on the branch of the epic, and a second commit writes the status and the merge down. When a step fails, both branches stay as they were.

With GitHub connected (`devflow sync status`) the commit is made by a pull request: the command pushes the branch of the epic and the branch of the task, opens the pull request into the branch of the epic, merges it as one commit that is bound to the head it pushed, brings that commit here, and closes the issue of the task, which GitHub does not do by itself because the merge is not into the default branch. The field `pr:` of the task then says `#12 (a1b2c3d)`. A step on GitHub that fails changes nothing here: the message says what was done there and what comes next, and the same command goes on from that point; a pull request that is open is not opened again. An issue that cannot be closed does not undo the merge; the message says so. The commit that writes the status is the only one that is not pushed yet: `git push` it, then `devflow task clean`.

Without a connection the squash commit is made on this machine, as it always was. A project that is carried to GitHub (`trackers: github`) then has `pr: pending (local a1b2c3d)` in the field, and `devflow sync push` catches up; a project without a tracker has `pr: local (a1b2c3d)`, because nothing waits.

`devflow task clean` removes what the finished tasks of the open epic left: their branches, here and on the remote, and the temporary paths that `.devflow/config.yml` names. It lists them first and then deletes them. A branch with commits that are not merged is kept and named; so is a path that leads out of the project or holds files that are in git. No new task starts before this list is empty.

```yaml
temporary:
  - tmp/
```

`devflow sync status` says whether GitHub is connected. A project is carried to GitHub only when `.devflow/config.yml` names it, whatever its remote is:

```yaml
trackers: github
```

There are three states, and each message names the next step. *Local only*: the configuration names no tracker, or the project has no remote; every merge is made on this machine. *Offline*: `gh` is not installed, not logged in (`gh auth login`), or GitHub does not answer; the work goes on here, and what needs GitHub is recorded as pending. *Connected*: GitHub answers for the repository of the remote. devflow starts the program `gh` with an argument list, keeps no token and sends nothing itself. The command changes nothing, here or on GitHub, and a project that is local only never asks GitHub anything.

For a project that names a tracker, `devflow sync status` also shows what waits and where the plan and GitHub differ:

- *Pending*: the issue of the epic or of a task that is `pending`, a task that was merged here (`pr: pending (local a1b2c3d)`) whose issue is not closed yet, and the branches of the open epic that the remote does not have in full, as far as the last push or fetch tells. `devflow sync push` carries them.
- *Differences*: the plan and GitHub say something else, for example an issue that was closed by hand while the task is open, or a pull request that was merged or closed on GitHub while the plan says otherwise. Each line gives both sides. A difference is only shown: it is never taken over, and the plan files stay the source until you decide. Without a connection the comparison is not made, and the command says so.

The command only asks GitHub (`gh ... view` and `list`); it never opens, merges, closes or edits anything, and it changes no file.

`devflow sync push` catches up with what waited for GitHub. Run it on the branch of the open epic, with GitHub connected; only the folder of the epic may have changes that are not committed. In this order it:

1. looks whether the remote moved: when a branch it is about to push has commits on the remote that are not here, it stops before it does anything, and shows where the branch stands there. You decide: take them in with a merge or a rebase, or leave them;
2. opens the issues that are `pending`, the one of the epic and those of the tasks;
3. pushes the branches that the remote does not have in full, also the branch of the epic with the tasks that were merged here;
4. closes the issue of every task that was merged here (`pr: pending (local a1b2c3d)`); such a task needs no pull request, and its field then says `local (a1b2c3d)`;
5. writes the numbers back as one commit that touches only the plan folder, `E03: Record what GitHub numbered`, and pushes it. An agent names its model at the end: `devflow sync push AI-<vendor>-<model>`.

A step that fails stops the rest: what was done stays done, is committed, and is named in the message, and what is left stays `pending`. The same command goes on from there, and nothing is opened twice. `devflow sync status` shows that nothing waits any more.

`devflow task next` names what comes next: the open task, the cleanup, the first task that waits for no other one, or that the epic is ready to close. `devflow status` ends with the same line.

`devflow rights` is what you let the agent do without asking. A right belongs to a kind of step, not to a tool, and there are four groups: `issue` (`open`, `update`, `close`), `pull-request` (`open`, `update`, `close`, `merge`), `git` (`commit`, `push`, `pull`) and `cleanup` (`delete`). `devflow rights show` lists every right as granted or not granted, and also what no right opens: the steps that are always yours (tags, releases, merging into `main` and `gh-pages`, the approval of tasks, the acceptance of an epic, manual criteria, medium and large plan changes, check commands, the release of a secret finding, rights themselves), and the steps that are always blocked (force push, direct commits and pushes to `main`, `develop` and `gh-pages`, skipped hooks, hand edits of rights, proofs, locked criteria, the kit and the hooks).

`devflow rights grant git` or `devflow rights grant git:push` grants a group or one right, and `devflow rights revoke ...` takes it back. Only you can: run it in a terminal of your own, where it asks you to type `yes`. A command of the agent is refused, and so is a terminal that cannot ask; nothing is changed then. The rights lie in `.git/devflow/rights` of the clone, so they are not committed, they do not make the working tree dirty, and they do not travel to another machine.

How a step of the agent is decided (the hook of Claude Code asks this, see below): the proof comes first. A step that needs a proof, such as a push, a pull request or `devflow task finish`, is **stopped** when the proof is missing, whatever is granted, and the message names the missing check. What is always blocked is **refused**. What is always the developer's is **asked**, also when every right is granted. Otherwise a granted right lets the step **pass**, and a right that is not granted makes the agent **ask**. A right belongs to the kind of step and not to the tool: `gh issue create`, `devflow task start` and `devflow epic start` need `issue:open`; `devflow task finish` needs `pull-request:open`, `pull-request:merge` and `issue:close`; `devflow task clean` needs `cleanup:delete`; `git push` needs `git:push`. A command that devflow does not know, such as `gh api`, is asked. So is a command that cannot be taken apart: one with a substitution (`$(...)`, backticks, `$VAR`), a here document, a group, a pipe into a shell, or a program that is not known. Write a commit message with `-m '...'` or `-F file` for that reason. Commands that only read, and the build and the tests, pass without a right.

`devflow setup claude` writes the hooks of devflow into `.claude/settings.json` of the project, which all who work on it share: `PreToolUse` for every tool, `PostToolUse` for shell commands, `Stop`, `SessionStart` and `SessionEnd`. Each calls the program of the project, `"$CLAUDE_PROJECT_DIR"/.devflow/bin/devflow hook <event>`. Whatever the file holds already stays as it is, also the hooks of the project at the same events, and a second run changes nothing. `devflow setup claude --remove` takes only the hooks of devflow out. A file that is not JSON, or has another shape than Claude Code reads, is refused and left as it is. Claude Code reads the hooks when a session starts, so start a new session afterwards. `devflow setup check` shows whether the hooks are in place (`agent hooks`) and whether Claude Code is 2.1.345 or later (`claude code`), the first version in which the hook gets the model of the agent; neither makes the command fail. `devflow status` says whether the rights are enforced: only where the hooks of Claude Code are in place, and in no other tool, where only the quality gates of the git hooks and of the devflow commands hold.

`devflow hook pre-tool-use` is what Claude Code asks before every tool of the agent; the settings of Claude Code call it, not you. It reads the event from the standard input and answers in the format of Claude Code: `allow`, `ask` or `deny`, with a reason that names the next step. A decision is no failure, so the exit code is 0. For a shell command it decides as described above, from the rights of this clone and the proof of the branch. It also writes the name of the model, without a suffix such as `[1m]`, to `.git/devflow/agent/<session id>`, where the git hooks find it for the tag of the agent's commits. What it cannot read, a tool it does not know (also those of an MCP server), an event without a model, and a command that cannot be taken apart are **asked**, never allowed. A tool that starts another agent (`Task`, `Agent`) is **denied**: one agent does the work. Tools that only look (`Read`, `Grep`, `Glob` and the like) are left to Claude Code. Before the agent changes a file (`Edit`, `Write`, `MultiEdit`), the same hook looks at the file and at how it would be after the change:

The steps that are always blocked cannot be reached another way round: a command that switches the git hooks off (`git -c core.hooksPath=...`, `git config core.hooksPath`, a `GIT_CONFIG_*` variable) is refused, any other writing `git config` is asked, a permanent branch entered and committed to or pushed in the same command line is refused (so is `git push` of `HEAD` on one), and a redirection (`>`, `>>`) into a file that a command writes (proofs, the kit, the rights, the hooks) is refused, into a file whose content decides (the configuration, `tasks.md`, the coding standards, `AGENTS.md`, `.gitignore`) it is asked.

- **Denied**, because a command writes it: the proofs (`docs/plan/<epic>/proofs/`), the status, the issue, the branch and the pull request of a task in `tasks.md`, the criteria of a task that was started (changing, ticking or removing one), `.devflow/` except the configuration, `CLAUDE.md`, the part of `AGENTS.md` and of `.gitignore` between the `devflow:start` and `devflow:end` lines, the git hooks, `.git/devflow/` (the rights) and `.claude/settings.json` (where the hooks of the agent are). Use `devflow epic update` to change the criteria of a started task.
- **Asked**: changing or removing a command of `.devflow/config.yml`, marking a check as not applicable, changing a value of the project, the coding standards after they were approved, and the project part of `AGENTS.md`. A command may be filled in where there is none.
- **Left alone**: everything else, also a file with the same name somewhere else, such as `examples/.devflow/version`; only the place from the root of the project counts, and `..` and links are followed. A file outside the project is no business of devflow.

The other events of Claude Code have a hook each, and each answers in its format and never fails a session:

- `devflow hook session-start` (SessionStart) runs `devflow session start` and hands its text to the agent: where the work stopped, the notes, the status and the next step.
- `devflow hook session-end` (SessionEnd) runs `devflow session stop` when the agent did not run it in this session, so that the facts are written whatever happens; it keeps the notes of an agent that did stop.
- `devflow hook post-tool-use` (PostToolUse) answers after a command that opens or merges a pull request, `devflow task finish` or `devflow sync push`: what it left is removed by `devflow task clean`, no new task starts before, and the next step is named.
- `devflow hook stop` (Stop) looks at the task of the branch. A task that has work, and no proof that is valid for the code of `HEAD`, is not done: the agent is told so once, with the command that is missing. When it was told already (`stop_hook_active`), when nothing is missing, and on a branch that is no task branch, the agent may stop.

An event that cannot be read, and a folder that is no project, are answered with nothing.

`devflow session stop` writes `docs/session.md`, so that a new session or a new agent continues from one file without being told anything. The script writes the facts: the branch, the open epic and task, what was done (the commits of this session), what is left (the open tasks, the cleanup, what waits for sync), where the work stopped (what is not committed or not pushed), the checks (whether the proof is valid for the code of `HEAD`, and its results), what waits for you (manual criteria, a blocked task, the acceptance of an epic) and the next step as one command. The file is overwritten at every stop and git ignores it: it describes one working copy at one moment, and everything that lasts is in the plan, the proofs and git.

The agent adds what no script can know, a line each time, through the same command: `devflow session stop "tried the card route; ruled it out because the bank refuses it"`. The notes stand in a part of their own at the end of the file. A stop without a note keeps the notes of this session; a new session does not carry the old ones.

`devflow session start` reads the file and compares it with the real state (the branch, the commit, the epic and the task). Where they differ, for example after work that was done outside a session, it shows the difference and trusts the real state. It shows the notes, then `devflow status` and the next step; reading this one output is enough to continue. Without a file the facts are rebuilt from git and the plan. A start does not rewrite the file.

`devflow setup check` shows whether everything devflow needs is in place. First it looks at the files:

- a file of devflow that is missing, with the command that restores it
- a file in git that `.gitignore` names
- a file or folder that `AGENTS.md` refers to and that does not exist; it looks at links and at paths in `code`
- git hooks that do not call devflow, with the lines that change it; this is only shown and refuses nothing

Then it runs every check command of `.devflow/config.yml` once, from the root of the repository, and shows which ones pass. A command that fails shows its output; the others still run. Every check needs a command, or a reason why the project does not have it:

```yaml
setup: npm ci
checks:
  lint: npx eslint .
  tests: npm test
not_applicable:
  screen: a command-line tool has no screens
```

`setup` is optional and runs first. The checks are `format`, `lint`, `unused_imports`, `compile`, `build`, `tests`, `architecture`, `functional`, `screen`, `end_to_end`, `coverage` and `dependency_scan`. The file takes plain values only; a command that needs quotes goes into a script.

A test proves a criterion when it carries its ID in its name, for example `e03_t02_c1_refuses_an_invalid_card` or `E03-T02-C1: refuses an invalid card`. The criterion is green when all these tests passed, red when one failed, and empty when none ran; a skipped test counts as not run. The command `tests` either prints the output of `cargo test`, or writes a JUnit XML report to the path that `results` names:

```yaml
results:
  tests: reports/junit.xml
```

A report that breaks off is refused, and so is one that the command did not write anew.

`devflow hook <name>` is what the git hooks of a project call. They stop a commit in the wrong place:

- **On `main`, `develop` and `gh-pages`** every commit and every merge is stopped. They change only by a merged pull request; the message names the branch to use, for `gh-pages` a `pages/<topic>` branch that starts from it.
- **On an epic branch** only changes in `docs/plan/` and a merge of `develop` pass.
- **On every branch** a staged file that a `.gitignore` names is stopped.

And a commit with the wrong message:

- **On a task branch** (`feature/E03-T02-card`) the message starts with `E03-T02: `, on an epic or fix branch (`epic/E03-payment`, `hotfix/E09-crash`) with `E03: ` or `E09: `. Merges and the branches `docs/`, `pages/`, `kit/` and `release/` need no ID. A branch of no known kind is stopped, with the command that renames it.
- **A commit of the AI agent** names its model on a line of its own, for example `AI-Anthropic-claude-opus-5-5`.

And a commit whose code does not pass the quick checks: `format`, `lint`, `unused_imports` and `compile`. No test runs. A commit of documents only (`docs/`, `AGENTS.md`, `CLAUDE.md`) and one on a `pages/` branch run none of them.

- **They see what is staged.** When there are other changes or new files that are not staged, the staged files are checked in a copy, `.git/devflow/staged`, and your files stay as they are. The `setup` command prepares the copy when it is new, and once more when a check fails there. git lists the copy as a worktree.
- **They get the names of the staged files** as `"$@"`, for example `lint: npx eslint "$@"`. There is no name when `devflow setup check` runs them, or when there are too many files; the command must check the whole project then.

And on every branch a commit in which `devflow secrets scan` finds something, or which the AI agent has not read itself (below).

Before a push the name of the branch on the remote decides:

| Branch | What a push needs |
|---|---|
| `main`, `develop`, `gh-pages` | Refused, also a forced one and a deletion. Only the first push, which creates the branch on the remote, is accepted, without any check. |
| `feature/`, `hotfix/` | The secret scan, and `format`, `lint`, `unused_imports`, `compile`, `build`, `tests` and `architecture`. They see the pushed commit, not the files in your folder. They do not run again when only documents changed since the last push, nor when the commit holds a proof of its task that is green for exactly this code (see below). |
| `docs/` | The secret scan, and `devflow plan check` on the files of the pushed commit. |
| `pages/`, `kit/`, `epic/`, `release/` | The secret scan. |
| Any other name | Refused, with the command that renames the branch. |

The scan reads every new commit, not only the last one: a secret that a later commit took out is still in the history. A tag is scanned the same way, because it brings its commits along. The deletion of other branches and of tags passes.

A push of a task branch does not repeat what is proven. When the pushed commit holds `proofs/T0X.md` of its task, and the task is `verified`, the checks are not run again and the output says so. The proof counts only when its fingerprint is that of the pushed code, devflow wrote it on this computer (the seal in `.git/devflow/proofs`), every check in it passed, and every criterion has its row: green for a test, open for `[epic]` and `[manual]`. A criterion that a later `devflow epic update` brought in has no row yet, so the checks run. Without such a proof, or with one for other code or changed by hand, they run as before.

git runs no commit hook for `git revert`, `git cherry-pick`, a rebase and a merge that only moves the branch forward. The push still checks what they made.

### Closing an epic

The review of an epic is required, and it comes after the last task. `devflow epic review` works on the checked-out branch of the open epic and stops while a task is not closed or the finished tasks left branches (`devflow task clean`). It shows what to read: `git diff develop...HEAD`, the criteria of the epic, the out-of-scope list and the coding standards. `devflow epic review clean` records that nothing was found, and `devflow epic review finding open|fixed|debt <what>` records a finding; a debt is added to `docs/plan/debts.md`. The note is written to `proofs/epic-review.md` with the fingerprint of the code that was read, and a review of older code is marked as outdated. The code has to be committed.

`devflow epic verify` runs the medium QA. It needs the checked-out branch of the open epic with every task closed and everything committed. Every check of the configuration runs, the slow ones too, on a frozen copy of the committed content in `.git/devflow/epic` (the copy is kept, so the next run only writes what changed; the `setup` command runs when the copy is new). The tests of every criterion of the finished tasks run again on the final code, and each `[epic]` criterion has to turn green. When `results: coverage:` names an lcov report, the lines of the files that the epic changed against `develop` must reach `coverage_threshold` (80 by default). The proof goes to `docs/plan/<epic>/proofs/epic.md` with the fingerprint, every criterion with its result, and a demo part: how to switch to the branch and build it, what was tried for each `[epic]` criterion, what each check said, and whether the review of the epic is complete for this code. A red result names the failures; each one becomes a task of the epic or is corrected. The command runs in the foreground; start it in the background of the terminal when it takes long.

`devflow epic accept` is the developer's step: it runs only in a terminal of their own, never for an agent. It refuses an epic without a proof for this code, with a proof that is not green, or without a review for this code. It shows the demo of the proof, asks each `[manual]` criterion that is still open (the ones that the developer answered when the task was finished carry their answer into the proof of the epic), and then asks whether the epic is accepted. Only `yes` counts. The acceptance is written into the proof with the fingerprint of the code; `devflow epic verify` writes the proof anew and so takes the acceptance away when the code changed.

### Secrets

`devflow secrets scan` reads the whole staged content of every file that is part of the commit, code and documents alike. It looks for:

- tokens of known services (AWS, GitHub, Google, Slack, Stripe, Anthropic, OpenAI, npm and others), private keys, and files such as `.env` or `*.p12`
- a password in an address, as in `postgres://user:...@host`
- a value with a telling name, such as `password`, `api_key` or `token`, when it has at least 8 characters and a digit or a sign in it
- text of 24 characters or more that looks random
- card numbers, bank account numbers (IBAN) and private email addresses

A finding names the file, the line, the column, the kind and at most the first four characters. The secret itself is never shown:

```
docs/setup.md:12:8: GitHub token (ghp_...)
```

Take the secret out and stage the file again. One that was pushed or shared before must be replaced at its service. References such as `${DB_PASSWORD}` and examples such as `changeme` are no findings.

The scan finds what looks like a secret. It misses a password made of plain words, a key of only small letters and digits without a telling name (it looks like a hash), and some random keys: about one of five with 24 characters, one of thirty with 40.

**The agent reads too.** Before a commit of the AI agent is made, it reads the staged changes for what a pattern misses, such as a password in a sentence:

```
devflow secrets review                       # shows the changes and their ID
devflow secrets review <id> clean            # or: finding "docs/setup.md:12 a password"
```

The record holds for exactly this staged content. Without it, or with a finding in it, the commit is stopped. A commit you make by hand needs no reading.

**Only you release a false alarm**, in a terminal of your own; a call by the agent is refused:

```
devflow secrets allow docs/setup.md:12:8 "the example of the manual"
devflow secrets allow review "it is only a story"    # a finding of the agent
```

The first one is written with your reason to `.devflow/allowed-secrets` and staged, so it belongs to the commit and holds for everybody. It covers this text in this file, on whatever line; the list holds no secret. The second one holds only for what is staged now.

Exit codes of every command: 0 passed, 1 something is not in order, 2 wrong use or an error of devflow itself.

## Limits

- It prevents mistakes and shortcuts, not bad intent.
- It proves that the agreed tests passed, not that they were the right tests.
- It has no CI server; everything runs on your machine.
- It does not use sub-agents or parallel agents. One agent does all the work.
