# devflow: product document

Status: draft for discussion (2026-12-21). The old kit is removed from `develop`; nothing of this design is built yet.

## 1. What devflow is

devflow is a workflow tool for a solo developer who builds a product with an AI coding agent. It carries the work from a product idea to a released product through fixed stages, and it checks every step with scripts and hooks instead of trusting the agent's word.

**The problem it solves.** A solo developer is product owner, architect, developer, reviewer and release manager at once. The agent writes the code, but nobody else checks it. Without a tool, "done" means "the agent said so", the plan drifts away from the code, and the developer is interrupted for every push and every pull request.

**What it does, in one sentence.** The developer decides at a few fixed moments; between them the agent works alone; at every step a script demands proof before the next step opens.

## 2. Principles

1. **Local first.** The Markdown files in the repository are the source of truth. GitHub, GitLab and Jira mirror them.
2. **Proof, not claims.** A task, an epic or a release is done when a script produced the proof. Neither the agent nor the developer writes proof by hand.
3. **A gate at every step.** Each step names what must be true before the next one starts.
4. **The developer's attention is the scarce resource.** The developer is asked only for decisions: product, plan, the tasks of an epic, plan changes, epic acceptance, epic cancellation, release, and any step whose right was not granted. The developer does not type the commands of the daily loop: hooks and the agent run them (section 15).
5. **Rights are enforced by code.** A granted step is done without asking. A step without a right is asked or blocked by a hook, never left to the agent's judgment.
6. **Single agent.** No sub-agents, agent teams or parallel agents. One agent may switch roles (planner, developer, reviewer, QA).
7. **One epic at a time, one task at a time by default.** A project may allow independent sub-tasks of the open epic to run in parallel (6.6).
8. **Checks grow with the size of the step.** A commit is checked in seconds, a task with its tests, an epic with functional tests, a release with everything.
9. **Configured per project.** The defaults below are the same everywhere; a project may change them in its own configuration, within the limits named in section 13.

## 3. Who does what

| | Decides | Works | Proves |
|---|---|---|---|
| Developer | product, plan, the tasks of an epic, plan changes, rights, epic acceptance, epic cancellation, release | answers questions, looks at the epic demo | answers manual criteria |
| Agent | nothing that the developer or a gate owns | asks, drafts, codes, tests, reviews, opens and merges PRs, cleans up | never; it only runs the scripts |
| Scripts and hooks | allow, ask or block at each step | run the checks, write status and proof | write every proof file |

## 4. Concepts

| Term | Meaning |
|---|---|
| Product | What is built, for whom, and what is out. One file: `docs/product.md`. |
| Release | A set of epics that ships together. Listed in `plan.md`. |
| Epic | One slice the user can see working. Two weeks at most. Has its own branch. |
| Task | A sub-task of an epic: at most about a day, one branch, one pull request. |
| Spike | A task whose result is a decision, not code. Its criteria are `[manual]`: the developer reads the decision record and answers when the task finishes (6.6). |
| Fix epic | A small epic with one branch and no task branches, for a hotfix or for a failure found before a release (6.11). |
| Criterion | A testable acceptance criterion of a task. ID: `E03-T02-C1`. |
| Proof | A script-written record that links each criterion to a test result and to the exact code it ran on. |
| Gate | The condition a step must meet. Checked by a script. |
| Right | A permission for the agent to do one kind of step without asking. |
| Fingerprint | The identity of the code content a check ran on (every tracked file except the `docs/` folder, `AGENTS.md` and `CLAUDE.md`). Proof is valid only for its fingerprint. |
| Coding standards | The rules for the code of this project, written by the agent from the approved technical decisions. One file: `docs/coding-standards.md` (6.3). |
| Agent guide | The short entry page every agent reads first: `AGENTS.md` (11.2). |
| Session file | A script-written note of where the work stopped: `docs/session.md`, ignored by git (6.12). |

## 5. The journey at a glance

| # | Stage | The developer's question | Output | Gate |
|---|---|---|---|---|
| 0 | Install | Is the project ready for the tool? | kit, hooks, rights, `.gitignore`, the permanent branches | `devflow init` ran, the hooks are active |
| 1 | Product definition | Is it worth building, and what exactly is it? | `product.md` | the developer's approval |
| 2 | Brainstorm and draft | Which way do we go? | a chosen direction, a rough cut | no open question |
| 3 | Plan | In which order, with which technology? | decision records, coding standards, `AGENTS.md`, `plan.md` with the epics | plan check, then approval |
| 4 | Skeleton | What is the thinnest thing that runs? | the check commands, one flow end to end | the check commands really run |
| 5 | Epic start | What does this slice deliver? | epic branch, `epic.md`, `tasks.md` | epic check, then the developer approves the tasks |
| 6 | Task loop | (the developer should not be needed) | merged tasks with proof | proof at every step |
| 7 | Plan change | What did we learn? | a recorded change | approval for medium and large changes |
| 8 | Epic close | Does this slice really work? | medium QA, a demo | acceptance, then merge into `develop` |
| 9 | Epic retrospective | What next? | updated plan, ideas, debts | none |
| 10 | Release | Is it ready to ship? | full QA, release notes, tag | the developer, always |
| 11 | After release | What comes back? | bugs and ideas in the plan | none |

The journey is a loop: stage 11 feeds stages 1 to 3.

### 5.1 Branch model (git flow)

| Branch | Created from | Receives code by | Merge method | Lives |
|---|---|---|---|---|
| `main` | (first commit) | pull request from a release or hotfix branch | merge commit | always |
| `develop` | `main` | pull request from an epic, a `docs/` or `kit/` branch, or the way back of a release or hotfix | merge commit (`docs/`, `kit/`: squash) | always |
| `gh-pages` | (own history) | pull request from a `pages/` branch | squash | always |
| `epic/E03-payment` | `develop` | pull requests of its tasks; commits that touch only the plan folder; merges from `develop` | squash per task | until the epic is in `develop` |
| `feature/E03-T02-...` | the epic branch | commits | | until merged |
| `docs/<topic>` | `develop` | commits (plan and documents only, `AGENTS.md` included; never code, and `.devflow/config.yml` only while `develop` has no code or its configuration cannot be read) | | until merged |
| `pages/<topic>` | `gh-pages` | commits (published pages only) | | until merged |
| `kit/<topic>` | `develop` | commits made by `devflow init` and `devflow migrate` (kit, hooks, configuration) | | until merged |
| `release/<version>` | `develop` | pull requests of fix epics; the version commit written by devflow | squash per fix | until merged into `main` and back into `develop` |
| `hotfix/E09-<topic>` (fix epic) | `main`, or a release branch | commits | | until its pull requests are merged |

Rules:
- Every project has the three permanent branches `main`, `develop` and `gh-pages`.
- Nobody commits or pushes to them directly, neither the agent nor the developer. The git hooks block it. Code reaches them only through a merged pull request. Without a remote, or without a connection, the same gate ends in a local merge made by the devflow command (section 12).
- The only exceptions belong to the install (6.0): the first commit that `devflow init` makes in a repository without commits, and the push that creates the three branches on a remote that does not have them yet, which the developer does once.
- Tasks flow into the epic branch, the epic flows into `develop`, a release flows from `develop` into `main`.

## 6. The stages in detail

### 6.0 Install

Purpose: the tool is in place before the first document is written, so that every later file has a branch, a hook and a check.

1. `devflow init` (section 14) makes the first commit and the three permanent branches `main`, `develop` and `gh-pages` (5.1). It brings the kit, the configuration file, the document skeleton, `AGENTS.md` with devflow's own part (11.2) and the default `.gitignore` (11.1). The first push that creates the branches on the remote is done by the developer; a project without a remote skips it (section 12).
2. The git hooks and the agent's hooks are installed (Claude Code, Codex or OpenCode, as the developer chooses).
3. The developer grants the rights they want to give (section 9).
4. From here on every session begins with `devflow session start` and ends with `devflow session stop` (6.12).

The documents of stages 1 to 3 (`product.md`, brainstorms, `plan.md`, decision records, the coding standards, the project part of `AGENTS.md`) are written on a `docs/<topic>` branch and enter `develop` by pull request.

### 6.1 Product definition

Purpose: agree on what the product is before anything is planned.

1. The developer describes the idea in their own words.
2. The agent asks one question at a time: who uses it, how they solve it today, the one thing the first release must do, what is left out on purpose, how we will know it works.
3. The agent objects where it sees a contradiction or too much for a first release.
4. The agent writes `docs/product.md`: user, problem, first release, out of scope, success measure, and the critical core (the code whose failure would hurt most, for example payment calculation or authorization).
5. The developer approves. Nothing is planned before that.

Done once per product; the file is updated when the product changes (a large plan change, section 6.7).

### 6.2 Brainstorm and draft

Purpose: turn an open topic into a direction. Used for the first plan and for every later feature or idea.

1. A file per topic in `docs/brainstorm/`: question, what we know, options with what speaks for and against each, open questions.
2. The agent asks the developer the open questions until none is left.
3. The chosen direction is written as a sketch: epics and the rough tasks of each.
4. The brainstorm is closed as planned (with the epic IDs) or dropped (with the reason). It stays as the record of why.

Work that is clear from the start, such as a small bug, skips this stage.

### 6.3 Plan

Purpose: a plan the developer approved, written so that a script can check it.

1. **Decisions.** Only decisions that are expensive to reverse are taken now, each as a decision record in `docs/architecture/adr/`. The language, the framework and the architecture are always among them, and the developer approves each decision record. The riskiest unknown becomes a spike in the first epics.
2. **Coding standards.** When the developer has approved the language, the framework and the architecture, the agent writes `docs/coding-standards.md` from those decision records, without being asked. In a project that already has code it reads the code first and keeps the conventions it finds.
   - It covers naming, folder structure, the boundaries between the layers, error handling, how tests are written, and security, each for the chosen language, framework and version.
   - A rule that a tool can measure becomes a setting of that tool (format, lint, architecture rules) when the skeleton is built (6.4); the file only names the tool. The file spells out only the rules no tool measures; the reviews check those (6.6, 6.8).
   - It names the decision records it is based on. When one of them is replaced, the agent proposes the matching change (6.7).
3. **Agent guide.** The agent fills in the project part of `AGENTS.md` (11.2).
4. **Releases and epics.** `docs/plan/plan.md` lists the releases, the epics of each, their order and their dependencies. Every epic is a vertical slice the user can see; "the database layer" is not an epic. The first epic is always the skeleton (6.4).
5. **Tasks.** An epic is cut into tasks when it starts (6.5), not all at once at the beginning. The plan stays alive.
6. **Plan check.** `devflow plan check` verifies the structure: IDs, names, every epic with goal and out of scope, dependencies without a cycle, every release with its must-have list, coding standards that name only decision records still in force, and an `AGENTS.md` whose references exist. It checks what exists: a document that is not written yet (no plan before this stage, no coding standards before the decisions) is not a failure.
7. The developer approves the plan, and with it the coding standards and the project part of `AGENTS.md`.

### 6.4 Skeleton

Purpose: a project in which every later gate can actually run. The skeleton is the first normal epic, `E01`. Without code there is no lint or test command, so the commands are filled in while the skeleton is built.

1. `E01` goes through stages 5 to 8 like every epic. It delivers one thin flow that runs end to end, with one test at each level (unit, functional).
2. Its tasks write the check commands into the configuration (section 13), together with the developer. The agent's write that fills in a command, `setup:` or `version:` for the first time is asked, once for the whole write; so is changing or removing one later (section 13). A command that does nothing (`true`, `:`, `exit`, `exit 0`, a lone `echo` or `printf`) counts as no command, and a write of the agent that sets a check to one is blocked.
3. Until a command exists, its step is shown as skipped and never counts as green. Inside `E01` a skipped step does not stop a task: a criterion that needs a missing command is marked `[epic]` and is proven when the epic closes. In every later epic a skipped step stops the task.
4. Gate of the skeleton epic, in addition to the normal epic gate: `devflow setup check` runs every command once and fails for one that is missing, empty or red. From here on no command may be empty. A check that does not exist in this project (for example screen tests in a command-line tool) is marked "not applicable" with a reason, and only the developer decides that. It is shown as not applicable, never as green, and no criterion can be proven by it.
5. The measurable rules of the coding standards (6.3) are set up in the format, lint and architecture tools here, so that the check commands enforce them from the first code on.

### 6.5 Epic start

1. Only one epic is open. `devflow epic start` refuses while another epic is neither closed nor cancelled, and while an epic this one depends on is not in `develop`. The only exception is a fix epic (6.11).
2. It creates the branch `epic/E03-payment` from the current `develop` and, if a tracker is connected, the epic issue.
3. The agent writes `epic.md` (goal, out of scope, decisions, epic criteria) and `tasks.md` (the tasks). Every epic criterion has an ID (`E03-C1`) and is proven like a criterion of a task: by a test that `devflow epic verify` runs, or by the developer's answer when it is marked `[manual]`. The line is `- E03-C1: <text>` or `- E03-C1 [manual]: <text>`; the number carries the ID of the epic, IDs are not used twice, and `[epic]` is not written on it, because it is about the whole epic already. `devflow epic check` refuses a draft epic with a line that breaks this, and names the line. An epic that was approved before this rule stays valid without the IDs.
4. Every task has: goal, criteria with IDs, out of scope, the documents it affects (or "none"), and the tasks it depends on.
5. A criterion that only a functional or screen test can prove is marked as proven at the epic (`[epic]`); a criterion no test can prove is marked `[manual]` (for example the decision of a spike, or a task that changes only documents).
6. Gate: `devflow epic check` (structure and rules), then the developer approves `tasks.md` once: the tasks, their criteria, and which criteria are `[epic]` or `[manual]`. The approved plan of the epic is the first commit on the epic branch, counted from the branch it was cut from (`develop`; for a fix epic `main` or the release branch). The epic criteria are approved with it and stay locked (6.7).

### 6.6 The task loop

Order: **start, commit, verify, push, review, pull request (open and merge), cleanup, next.**

**Start**
1. `devflow task start E03-T02` refuses if a task it depends on is not merged.
2. It opens the issue (if a tracker is connected), writes the number into `tasks.md`, creates `feature/E03-T02-card-registration` from the epic branch, sets the status to `in_progress` and locks the criteria (6.7).

**Commit** (many times)
3. The `pre-commit` hook checks the staged files only: format, lint, unused imports, compiling the code they belong to, and the secret scan in two passes (below). No tests. It refuses a staged file that an ignore rule names (11.1). It refuses a commit on `main`, `develop` and `gh-pages`. On the epic branch it accepts only a commit that touches nothing but the plan folder, and a merge from `develop`.
4. The `commit-msg` hook requires the ID that fits the branch: the task ID on a task branch (`E03-T02: ...`), the epic ID on an epic or fix branch (`E03: ...`), and none on `docs/`, `pages/`, `kit/` and release branches or on a merge commit. A commit made by an AI agent ends with the tag `AI-<vendor>-<model>` on a line of its own, for example `AI-Anthropic-claude-fable-5-2`; the agent's hooks mark every command the agent runs, and the git hook refuses a marked commit without the tag; the squash message of the pull request repeats it. The author of the commit stays the developer.

**Secret scan at a commit.** It covers everything that is staged, code and documents alike.
- Pass 1, the scanner: `devflow secrets scan` searches the staged content for passwords, tokens, keys, connection strings and private data (known patterns and high-entropy strings). A finding stops the commit.
- Pass 2, the agent: on an agent's commit the agent also reads the staged diff for what a pattern misses (a password in a comment, in an example, in a document) and records the result with `devflow secrets review`, bound to exactly the staged content. The `pre-commit` hook refuses a marked commit without that record, or with a finding in it. A commit the developer makes by hand gets pass 1 only.
- Only when both passes are clean does the commit go through. A false alarm is released by the developer alone (`devflow secrets allow`, with a reason); the agent cannot release a finding.
- The second pass is a second look, not proof: the scanner is the gate; the agent's reading adds to it and never replaces it.

**Verify**
5. `devflow task verify` runs, for all commits of the task together: the commit checks, the build, the tests of the task and of the code it affects, and the measurable architecture rules. It refuses to start while a file that counts for the fingerprint has uncommitted changes.
6. It writes `proofs/T02.md`: one row per criterion with the test, what it shows, the result and the fingerprint. `[epic]` and `[manual]` criteria are listed as open.
7. It ticks the proven criteria in `tasks.md`. The agent never ticks them.

**Push**
8. The `pre-push` hook demands what verify demands. If a green verify exists for exactly this fingerprint, it does not run the tests again; otherwise it runs them. It refuses any push to `main`, `develop` and `gh-pages`. On other branches it demands what fits the branch: on a fix branch the task-level checks; on an epic or release branch nothing beyond the rule of step 3, because their code came through checked pull requests; on `docs/`, `pages/` and `kit/` branches the secret scan and, for `docs/`, the plan check over the documents that exist (6.3).

**Review** (optional for a task; the required review is at the epic, 6.8)
9. The agent switches to the reviewer role and reads the whole diff of the task against the criteria, the out-of-scope list, the coding standards and the architecture rules that no tool measures.
10. A finding is fixed (back to step 3) or recorded as a debt. The agent records it with `devflow task review`, and the script writes it into the proof file as a note. It is a second look, not proof. A project may make it required in its configuration.

**Pull request: open and merge**
11. `devflow task finish` checks again by itself, without trusting the hooks: the proof matches the fingerprint of the branch, every criterion is green or marked `[epic]` or `[manual]`, the affected documents are updated or declared "none", and the branch contains the current epic branch. The `[manual]` criteria of a spike are asked now, not at the epic close: the developer reads the decision record and answers, and the task merges only after that.
12. It opens the pull request into the epic branch, merges it as one commit (squash), and closes the issue itself: the tracker does not close it, because the merge is not into the default branch. Without a remote or a connection it makes the same squash merge locally (section 12).
13. After the merge it writes the pull request number and the merge commit into `tasks.md` and sets `completed`, as a commit on the epic branch that touches only the plan folder. The epic branch accepts it because it touches only the plan folder (step 3).

**Cleanup**
14. `devflow task clean` first lists, then deletes what belongs to this task: the local and remote branch, its worktree, the temporary paths named in the configuration, and Docker images labelled with the task ID. It deletes only what devflow created or the configuration names.
15. The task is `completed` at step 13, but the next task does not start before the cleanup list is empty.

**Next**
16. `devflow task next` names the next task that has no open dependency.

**Parallel tasks inside the epic**
- Default: one open task. A project may raise the limit in its configuration (section 13); the rules below apply then.
- Tasks may be open at the same time only when neither depends on the other in `tasks.md`.
- There is still one agent. It switches between the tasks; each task has its own branch and its own worktree.
- A task that finishes second first takes the epic branch in. Its fingerprint changes, so its proof drops and verify runs again. Two tasks that are each green cannot break the epic branch together unnoticed.
- Each task edits only its own section of `tasks.md` and its own proof file.

**Short path for a bug**
- A bug fix always starts with a red test that reproduces the bug; then the fix. The rest of the loop is the same.
- A bug in the area of the open epic becomes a new task of that epic (a medium plan change, 6.7).
- Any other bug that can wait becomes a small epic of its own in `plan.md` and goes through the normal flow, without a brainstorm.
- An urgent bug in the released version is a hotfix (6.11).

### 6.7 Plan change

The agent never changes the scope silently. It proposes.

| Size | Examples | How |
|---|---|---|
| Small | a note, a clarification, a technical detail | the agent writes it |
| Medium | add or change a criterion, split a task, add or cancel a task, change the coding standards or the project part of `AGENTS.md` | `devflow epic update` (the open epic) or `devflow plan change` (an epic not started yet, the order, a release, the coding standards, `AGENTS.md`) shows the change and its effect (which proof drops, which task waits); the developer approves; date and reason are recorded in `epic.md` or `plan.md` |
| Large | the goal of an epic, the scope of the product, an architecture decision | back to brainstorm (6.2); a decision is replaced by a new decision record, and the coding standards follow it; the open epic is then updated (`devflow epic update`) or cancelled (below) |

Rules:
- **Criteria lock.** From task start on, the criteria of a task change only through an approved plan change. A hook refuses the edit otherwise, so that a criterion cannot be loosened to get green.
- **A merged task is never edited.** A change to finished work is a new task.
- **The epic criteria are locked from the approval.** An epic criterion that is gone, changed, relabelled (`[manual]`) or added is refused by `devflow epic check` until `devflow epic update --approved` records it with the epic ID in the change log. An epic that was approved without IDs has no such lock.
- **Only the changed criterion loses its proof.**
- **An epic that grows is split.** The remaining tasks move to a new epic in `plan.md`.
- Changes to the plan folder made for the open epic (its `epic.md` and `tasks.md`, its status in `plan.md`) are committed on the epic branch. Other changes to `plan.md`, and changes to `product.md`, decision records, the coding standards or the project part of `AGENTS.md`, always go through a `docs/<topic>` branch and a pull request into `develop`, also while an epic is open; the epic then takes `develop` in. A document that a task itself changes (a README section, the decision record of a spike, the start command in `AGENTS.md`) is committed on the task branch.
- Ideas that come up during work go to the idea box (`docs/plan/ideas.md`) and are looked at in the epic retrospective (6.9), not in the middle of a task.

**Cancelling an epic** (always the developer's decision)
1. `devflow epic cancel` shows what exists: merged tasks, open tasks, branches, issues.
2. If the merged work should stay, the epic is not cancelled: its remaining tasks are cancelled with `devflow epic update` and the epic closes the normal way (6.8) with the smaller scope.
3. Otherwise the code is dropped: the epic branch is never merged. The open tasks and the epic are set to `cancelled` with date and reason; their issues are closed as not planned; branches, worktrees and temporary files go through the cleanup list.
4. The plan folder of the epic, with the reason, reaches `develop` through a `docs/<topic>` branch, so the record of why stays. Only then the next epic may start.

### 6.8 Epic close

1. Gate before anything runs: every task is `completed` or `cancelled`, every completed task has a proof that was valid for the code it was merged with, and no task or cleanup is left open.
2. The epic branch takes the current `develop` in (a hotfix may have landed there).
3. **Epic review (required), before the medium QA.** In the reviewer role the agent reads everything the epic changed against the epic criteria, the out-of-scope list, the coding standards and the architecture rules. A finding becomes a task of the epic or a recorded debt; a new task sends the epic back to the task loop. The agent records the review with `devflow epic review`; the epic does not close without it. The review is recorded for a fingerprint: when the code changes afterwards (a new task, a merge that brings code), the review is repeated for what changed.
4. `devflow epic verify` runs the medium QA in the background on a frozen copy of the epic branch, over everything the epic changed (the difference between `develop` and the epic branch): the commit checks, the full build, the tests, the architecture rules, and now also the functional and screen tests, the tests of the critical core, the coverage threshold (80% on the code the epic changed) and the dependency scan. The tests of all task criteria run again here on the final code of the epic, and every `[epic]` criterion and every criterion of the epic itself must turn green. The `setup:` command runs again whenever the content of the copy changed, and the copy lies outside the project folder, so that no tool finds the installed packages of the working copy.
5. The script writes `proofs/epic.md`: the criteria of its tasks and those of the epic itself, each with its result (green, red or empty by the lines of the checks, open for a `[manual]` one; a red or empty one leaves the epic unproven), and a demo part a person can follow: how to start it, what was tried, screenshots or outputs.
6. The `[manual]` criteria that are still open, those of the epic itself included, are asked (those of a spike were answered at its task, 6.6). Only the developer answers them.
7. The developer looks at the demo and accepts the epic (`devflow epic accept`, the developer's step).
8. `devflow epic close` checks that the proof still matches the fingerprint and that the epic branch contains the current `develop` (if `develop` moved, step 2 runs again; when that brings code, steps 3 and 4 run again too and the acceptance is asked again), sets the epic to `completed` in `plan.md` as the last commit on the epic branch (it touches only the plan folder), opens the pull request into `develop` and merges it with a merge commit, so the epic can be reverted as one unit. The status is written before the merge because nothing is committed on `develop` directly; it counts only together with the merge that git shows, and `devflow status` reports an epic that says `completed` without it. The epic issue closes; the epic branch is cleaned up.
9. If the medium QA is red, the failures become new tasks of the same epic and the loop continues.

### 6.9 Epic retrospective

A short look back before the next epic: what was learned, the idea box, the debt list. The result is an updated `plan.md` through the plan change rules, or nothing.

### 6.10 Release (git flow)

**Prepare**
1. `devflow release check`: every epic of the release is closed and merged into `develop`, and its must-have list is covered. The project must also report the version of the release: the command of `version:` in `.devflow/config.yml` (section 13) runs in a clean copy of `develop` and must print the number. When the project names a command that raises it (`raise_version:`), `release start` raises the version and this comparison is left to it; otherwise the developer raises the version in the project's own files before the release starts.
2. `devflow release start 1.2.0` cuts `release/1.2.0` from `develop`. From here on `develop` is free for the next epic; nothing new enters the release.
3. The release notes (`docs/releases/<version>.md`) are generated from the closed epics. devflow commits them on the release branch. With `raise_version:` it runs that command there too and commits what it changed; these two are the only direct commits a release branch accepts. The version is the name of the branch and of the tag; devflow itself writes it into no other file. `release start` makes the same comparison again: before it cuts the branch, or after the command has raised it.

**Verify**
4. `devflow release verify` runs the full QA on the release branch: every test of every epic, all screens, the whole end-to-end set, the secret scan over the history and the dependency scan. Nothing is narrowed to "what changed". It runs on a clean copy outside the project folder, where the `setup:` command always runs first. It first compares the version that the project reports on the release branch with the number of the release.
5. What the full QA finds is fixed on the release branch only. What one full QA run finds is collected in one fix epic (6.11) cut from the release branch, with one task that lists the failures (several failures often have one cause; the agent splits the task when they do not), and one pull request into the release branch. No features. The full QA runs again once, after that pull request is merged, not after every single fix.

**Ship** (every step here is the developer's decision)
6. `devflow release ship` refuses without a green full QA for exactly this fingerprint, and once more when the project reports another version than the release, before anything is pushed. Then: pull request from `release/1.2.0` into `main`, merged with a merge commit.
7. The tag `v1.2.0` is set on that merge commit and the release is published with its notes. If the project ships compiled files, they are built from the tag in a clean copy, packed with their checksums and attached to the release. The package holds only compiled files, no source. `devflow release package <version>` builds them for the targets that `package:` in `.devflow/config.yml` describes (`macos_arm64`, `linux_x64`); `release ship` asks after the yes whether they are built here or on the host (when the host has a workflow for it) and, for a build here, calls it once the tag is set and before the tag is pushed, so that a package that cannot be built leaves no tag on the remote. A release that the host already has for the tag is not published a second time. With the host as the place of the build, the tag is pushed without a local build, the release is made with its notes, the run of the workflow for the tag is found or started and waited for, and the release must hold the archive and the checksum file of every target before the ship counts as done; a ship that stops there goes on from the run, without a second tag or release. `devflow fix ship` takes the same two ways. This is the only place where compiled files leave the machine: they are never committed to git (11.1).
8. If the project publishes pages, they are updated by a pull request from a `pages/` branch into `gh-pages`. (`release ship` does not do this yet; it is recorded as a debt.)

**Return**
9. `devflow release finish`: pull request from `release/1.2.0` back into `develop` (merge commit), so the fixes of step 5 are not lost. The task-level checks run on the merged result first. An open epic takes `develop` in at its next task boundary.
10. The release is not finished before step 9. Then the release branch is deleted locally and on the remote; the tag stays.

### 6.11 After release

**Fix epic: hotfix and release fix (git flow)**
1. A fix epic is a small epic with a normal epic ID and one branch, `hotfix/E09-<topic>`. `devflow fix start` takes the next free epic ID from the plan in `develop` and cuts the branch from `main` for an urgent bug in the released version (a hotfix), or from the release branch for a failure the full QA found before a release (6.10, step 5). It writes `epic.md` and `tasks.md` like every epic, usually with one task, and adds the epic to `plan.md` on the fix branch; the developer approves its criteria. It is the only epic that may be open beside another one; the open epic waits meanwhile, and only one fix epic is open at a time.
2. There are no task branches: the work is committed on the fix branch itself, with the epic ID in the message. First commit: a red test that reproduces the bug. Then the fix, with the commit checks.
3. `devflow fix verify` runs the task-level checks and writes the proof of the criteria. For a hotfix it first compares the version that the project reports on the fix branch with the next patch number (`v1.2.0` gives `1.2.1`): the fix epic raises that version itself, with `raise_version:` right after the commit of its approved plan or else by hand, so `fix start` does not check it, because `main` still reports the old number. The required epic review follows (`devflow epic review`). A fix epic has no medium QA and no separate acceptance: the full QA covers the first, and the developer's decision to merge is the second.
4. Hotfix: `devflow fix ship` sets the version (`v1.2.1`) and the release notes as one commit written by devflow, runs the full QA on the fix branch (which compares the reported version again) and refuses without a green one. Only then the pull request into `main` (merge commit) and the tag; both are the developer's decision.
5. Release fix: `devflow fix ship` opens the pull request into the release branch (squash); the full QA of the release runs again there (`devflow release verify`).
6. `devflow fix finish`. Hotfix: pull request from the fix branch back into `develop` (merge commit), after the task-level checks on the merged result; the issue closes with this one, not with the merge into `main`. Release fix: the issue closes after the merge into the release branch; the code returns to `develop` with its release (6.10, step 9). The status `completed` is written on the fix branch before its last pull request, as in 6.8: for a hotfix by `fix finish`, for a release fix by `fix ship`.
7. Cleanup removes a fix branch when its pull requests are merged: for a hotfix both of them, into `main` and into `develop`; for a release fix the one into the release branch.

**Everything else**
- A bug that can wait goes into the plan (6.6, short path for a bug).
- A new idea starts at 6.2.

### 6.12 Session start and stop

Purpose: a new session, or a new agent, continues from one file without the developer retelling anything. It applies in every stage.

**Stop**
1. `devflow session stop` writes `docs/session.md`. The script writes the facts; nobody types them:
   - date, branch, the open epic and task, the step of the task loop;
   - what was done in this session: commits, verified and merged tasks, pull requests, plan changes;
   - what is left: the open tasks of the epic, the next task, cleanup that is still open, changes waiting for sync;
   - exactly where the work stopped: uncommitted and unpushed changes, the last devflow command and its result;
   - checks and tests: the last result of each level, what is red and why, which proof is valid for the current fingerprint;
   - what waits for the developer: questions, approvals, manual criteria, steps without a right;
   - the next step, as one command.
2. The agent adds what no script can know (what it was trying, what it ruled out, a trap it found) through the same command, in a notes part of the file.
3. The file is overwritten at every stop. It is ignored by git (11.1) and never committed: it describes one working copy at one moment, and everything lasting is already in the plan, the proofs and git.

**Start**
4. `devflow session start` reads the file and compares it with the real state (git, plan, proofs). Where they differ, for example after work done outside a session, it shows the difference and trusts the real state.
5. It then shows `devflow status` and the next step. Reading this one output is enough to continue.

In Claude Code the SessionStart hook runs `session start`, and the SessionEnd hook runs `session stop` when it was not run. A session that ended without a stop loses only the notes; the facts are rebuilt from git and the plan at the next start.

## 7. Check levels

| Level | When | Scope | Format, lint, imports, compile | Build | Tests | Architecture rules | Functional and screen | Everything |
|---|---|---|---|---|---|---|---|---|
| Commit | `pre-commit` | staged files | yes | | | | | |
| Task (light QA) | verify, `pre-push`, task finish | all commits of the task | yes | yes | affected | yes | | |
| Epic (medium QA) | epic verify | all changes of the epic | yes | full | affected | yes | yes | |
| Release (full QA) | release verify, before every merge into `main` | the whole product | yes | full | all | yes | all | yes |

Also at the epic and release levels: the coverage threshold (80% on changed code: for an epic what the epic changed, for a release what changed since the last release), the dependency scan and the tests of the critical core; at the epic level also the required review of the whole epic. None of these runs on a commit. Every commit gets the secret scan (6.6).

The configuration may move the first level of a check with `when:` (`commit`, `task` or `epic`): the check then runs at that level and at every later one. A check that is not named keeps the place of the table. The epic and release levels run every configured check whatever `when:` says, and `tests` is never later than the task, because it proves the criteria of the task. A change of `when:` by an agent is always asked to the developer.

The levels exist to save the developer's time: the heavy checks run rarely, the light ones often. A commit takes seconds. The light QA of a task runs only what the task touched and takes minutes; it runs no functional tests, screen tests, coverage or dependency scan unless the project moves one of them to the task with `when:`. The medium QA runs once per epic, in the background on a frozen copy. The full QA runs once per release, on the release branch, which is the content of `develop` at the cut; it is the only place where everything runs. A check that already has a valid proof for the same fingerprint is never run twice.

Which QA guards which merge: a task enters the epic branch after the task-level checks; an epic enters `develop` after the medium QA (epic level); every merge into `main`, a release or a hotfix, comes after the full QA (release level). A `docs/` branch changes no code: only files under `docs/`, Markdown files and `.gitignore`; the hooks refuse any other file there. It needs the plan check and the secret scan; a `pages/` branch needs the secret scan; a `kit/` branch needs `devflow setup check` and is always merged by the developer. An epic lasts two weeks at most; a longer one is split (6.7).

## 8. How proof works

1. A criterion has an ID; the test that proves it carries the ID in its name (`test_E03_T02_C1_...`; upper and lower case count as the same). An ID in a comment proves nothing.
2. The commands of the tests, the functional tests, the screen tests and the end-to-end set write one line for each test: `passed <test>`, `failed <test>` or `skipped <test>`. The script links these lines to the criteria over all checks that ran: green when a test passed and none failed, red when one failed, empty when none ran. The core reads no other format: a command that prints another one is wrapped by a script that writes these lines. A command that ends with an error refuses the step, whatever its lines say, and the checks after it do not run.
3. Every proof records the fingerprint of the code it ran on. A code change makes the proof invalid; a change under `docs/`, in `AGENTS.md` or in `CLAUDE.md` does not. The proof of a task is valid for the code the task was merged with; later merges do not reopen it, because the medium QA runs the tests of every criterion again on the final code of the epic (6.8).
4. Proof files are written only by the script. Review notes and the developer's answers also enter them through a command (`devflow task review`, `devflow task finish` for the answers of a spike, `devflow epic review`, `devflow epic accept`). A hook refuses a hand edit, and the finishing commands compare the proof with the code again instead of believing the file.
5. An epic does not close with an empty or red row, an open manual criterion, or a proof for another fingerprint.
6. A `[manual]` criterion is proven by the developer's recorded answer. Which criteria are `[epic]` or `[manual]` is part of what the developer approves at epic start (6.5), so a task cannot be emptied of proof by relabelling its criteria.

## 9. Rights

**Grantable rights**

| Group | Rights |
|---|---|
| Issue | open, update, close |
| Pull request | open, update, close, merge (into the epic branch, a release branch and `develop`) |
| Git | commit, push (every branch except the permanent ones), pull |
| Cleanup | delete what the cleanup list shows |

**How a step is decided**

| Right | Proof for the step | Result |
|---|---|---|
| granted | complete | the agent does it without asking |
| not granted | complete | the hook makes the agent ask the developer |
| any | missing | the step stops until the missing check is done |

- A right belongs to the kind of step, not to the tool: `gh issue create` and `devflow task start` need the same right. An unknown writing command (for example `gh api`) is asked. A command that is exactly an approved check of `.devflow/config.yml`, or that begins with an entry of its list `run:`, is not asked; each part of a chained command is decided on its own.
- **Always the developer:** tags, releases, merging into `main` and `gh-pages`, approving the tasks of an epic, epic acceptance, manual criteria, medium and large plan changes, cancelling an epic, merging a `kit/` branch (a pull request whose head is one, whatever its base, and a local `git merge` or `git pull` that names one, here or on a remote), changing or removing a check command, changing the list `run:` or the command `raise_version:`, marking a check as not applicable, releasing a secret finding, granting and revoking rights.
- **Always blocked:** force push, direct commits and pushes to `main`, `develop` and `gh-pages`, skipping hooks, hand edits of rights, proof files, locked criteria, the kit (with its part of `AGENTS.md`) and the hooks themselves. The local merge that a devflow command makes without a remote, and its later push by `devflow sync push`, are not direct commits in this sense (section 12). Skipping hooks is blocked for the agent by its adapter; git cannot stop the developer from doing it, which is one reason the finishing commands check again by themselves.
- Rights are stored inside the `.git` directory of the clone: they are not committed, they do not make the working tree dirty, and they do not travel to another machine by accident.
- Rights limit the agent. The quality gates of the git hooks apply to everyone, the developer included.
- **Agent or developer.** The agent's hooks mark every command the agent runs. A developer-only step refuses a marked command. Marked or not, it always asks for confirmation in an interactive terminal and refuses without one, so it stays the developer's step in a tool without an adapter too.
- **Approvals.** A command with `--approved` records a yes of the developer. The agent may run it only after the hook asked: the hook leaves a mark for exactly this command and this content of the document, and the command refuses the agent without it. The mark is used up when the command succeeds; when it stops half way and the document did not change, the developer is not asked again. Without a hook that can ask, the developer runs the command in a terminal. The mark stops an accident, not an agent that forges it.
- **Agent tools without an adapter.** Rights are enforced only where an adapter exists (Claude Code, Codex and OpenCode so far). In another tool the quality gates of the git hooks and of the devflow commands still hold, but tracker commands such as `gh` are not checked, and the AI tag and the agent's secret review (6.6) cannot be demanded; `devflow status` says so.

## 10. Enforcement

One core, and thin layers around it: the git hooks, and one adapter per agent tool. Every layer asks the same core, so they cannot decide differently.

| Layer | Hook | What it does |
|---|---|---|
| Git | `pre-commit` | commit-level checks, secret scan (the scanner, and the agent's recorded review on an agent's commit), ignored files, protected branches |
| Git | `commit-msg` | the ID that fits the branch; the tag `AI-<vendor>-<model>` on an agent's commit |
| Git | `pre-push` | what fits the branch (6.6): task-level checks or a valid proof; protected branches |
| Claude Code | SessionStart | runs `devflow session start`: where we stopped, what is next, what waits for the developer |
| Claude Code | SessionEnd | runs `devflow session stop` when it was not run |
| Claude Code | PreToolUse (shell) | for git, tracker and devflow commands: allow, ask or block by right and proof |
| Claude Code | PreToolUse (file edit) | blocks hand edits of rights, proof files, locked criteria, the kit (with its part of `AGENTS.md`) and hooks; asks before a check command is changed, removed or marked not applicable, and before approved coding standards or the project part of `AGENTS.md` are changed |
| Claude Code | PostToolUse | after a pull request or merge: updates the task, reminds of the cleanup |
| Claude Code | Stop | names what is missing when a task is called done without proof |
| Claude Code | sub-agent tools | blocked: single agent |

Git hooks can only pass or stop; asking is the job of the agent's hooks. An adapter whose tool cannot ask blocks instead.

**Agents.** Claude Code, Codex and OpenCode are supported, each by one thin adapter (decision record 0009). The table above is the full set of Claude Code; Codex has the same events, except that it cannot ask, so every ask is a block, and OpenCode has hooks before and after a tool only (no stop and no session events). Another tool has only the quality gates of the git hooks and of the devflow commands, and rights are not enforced there (section 9). `docs/agent-adapters.md` has the details of each tool.

## 11. Files and names

```
.gitignore                   default block written by devflow (11.1)
AGENTS.md                    entry page for every agent (11.2)
CLAUDE.md                    one line that imports AGENTS.md, for Claude Code
.devflow/                    the kit; never edited by hand
  bin/devflow                the program, built for this machine; ignored by git (section 14)
  version                    the devflow version this project runs
  config.yml                 the project's configuration (section 13); owned by the project
docs/
  session.md                 where the work stopped; ignored by git (6.12)
  logs/                      raw outputs of checks and QA; ignored by git
  product.md
  coding-standards.md        written from the technical decisions (6.3)
  brainstorm/2026-12-21-payment.md
  architecture/adr/0001-database.md
  plan/
    plan.md                  releases, epics, order, dependencies, status
    ideas.md                 idea box
    debts.md                 known shortcuts
    E03-payment/
      epic.md                goal, out of scope, decisions, epic criteria, change log
      tasks.md               every task: goal, criteria, status, issue, branch, PR
      proofs/
        T01.md               written by the script
        T02.md
        epic.md              medium QA and demo
```

| Thing | Pattern |
|---|---|
| Epic folder and branch | `E03-payment`, `epic/E03-payment` |
| Task branch | `feature/E03-T02-card-registration` |
| Criterion | `E03-T02-C1` |
| Commit message | `E03-T02: Add card validation` on a task branch; `E09: ...` on an epic or fix branch |
| AI tag (last line of an agent's commit) | `AI-<vendor>-<model>`, e.g. `AI-Anthropic-claude-fable-5-2` |
| Version tag | `v1.2.0` |
| Other branches | `docs/<topic>`, `pages/<topic>`, `kit/<topic>`, `release/1.2.0`, `hotfix/E09-<topic>` |

The local ID is the identity of a task. Tracker numbers are references and may be several: `issue: github#41, jira#PAY-12`. Names use ASCII. The name of a task may have spaces; its branch is made from it in lower case with `-`. Other names have no spaces. A task in `tasks.md`:

```
## T02 Card registration
status: in_progress | issue: github#41 | branch: feature/E03-T02-card-registration | pr: | depends: T01
Goal: The user can save a card.
- [ ] E03-T02-C1: An invalid card is refused.
- [ ] E03-T02-C2 [epic]: The saved card is shown on the screen.
Out of scope: deleting a card
Documents: README (payment section)
```

An epic in `plan.md`, under the heading of its release (`## Release 0.1.0: ...`, followed by its must-have list):

```
### E03 payment
status: planned | depends: E01, E02
Goal: The user can pay with a saved card.
Out of scope: refunds
Notes: optional
```

What git already knows (commits, merge state) is read from git and shown by `devflow status`; it is not typed into files by hand.

**Status cycle.** A status is written only by a devflow command, never typed by hand; a hook refuses the edit.

| Status | Task | Epic | Set by |
|---|---|---|---|
| `planned` | written in `tasks.md`, not started | listed in `plan.md`, not started | `epic start` (tasks), `plan new`, `plan change` |
| `in_progress` | branch open, work under way | epic branch open | `task start`, `epic start`, `fix start` |
| `blocked` | cannot continue: waits for a decision, an approved plan change or another task; the reason is recorded | waits for a fix epic or for a decision of the developer | `task block` with a reason, `task unblock`; for an epic automatically while a fix epic is open, or by `epic update` |
| `verified` | green proof for the current fingerprint | green medium QA for the current fingerprint | `task verify`, `epic verify`, `fix verify` |
| `accepted` | (not used) | the developer accepted the demo | `epic accept` |
| `completed` | merged into the epic branch, issue closed | merged into `develop`, issue closed | `task finish`, `epic close`, `fix finish` (`fix ship` for a release fix) |
| `cancelled` | dropped, with date and reason | dropped, with date and reason (6.7) | `epic update` (a task), `epic cancel` |

Allowed moves:
- Task: `planned` → `in_progress` → `verified` → `completed`. An epic adds `accepted` between `verified` and `completed`. A fix epic does not: it has no medium QA and no separate acceptance (6.11), so its `verified` means green task-level checks, and it goes from `verified` to `completed`.
- `in_progress` ↔ `blocked`, in both directions; a blocked task counts as open for the limit of parallel tasks.
- `verified` or `accepted` falls back to `in_progress` by itself when the fingerprint changes: the status never says more than the proof.
- `cancelled` is reachable from every status except `completed`. `completed` and `cancelled` are final; a change to finished work is a new task.
- A red check changes no status: the task stays `in_progress` until a verify is green.

### 11.1 Ignored files (`.gitignore`)

`devflow init` writes a default block into `.gitignore`, between two marker lines. An existing `.gitignore` is kept and the block is added; `devflow migrate kit` renews only its own block; the project adds its own lines outside it.

| Group | Ignored by default |
|---|---|
| devflow | `.devflow/bin/`, `docs/session.md`, `docs/logs/` (raw outputs of checks and QA), the temporary paths of the configuration, the worktrees devflow creates |
| Agent tools | the per-machine files of Claude Code, Codex and OpenCode: local settings, session data, caches, worktrees. The shared settings that carry the hooks are committed. |
| Node.js | `node_modules/`, package manager caches and debug logs |
| Build output | `dist/`, `build/`, `out/`, `target/` and what the build command of the project writes |
| Caches and reports | tool caches (`.cache/` and the like), coverage reports, test result files |
| Generated code | the directories the configuration names as generated |
| Secrets | `.env` and `.env.*` (not `.env.example`), key and certificate files |
| System and editor | `.DS_Store`, editor folders, swap files |

Rules:
- The groups for other stacks (Python, Java, Go and so on) are added from the stack that `devflow init` finds or the developer names.
- Proof files, the plan and the configuration are never ignored: they are the record.
- The `pre-commit` hook refuses a staged file that an ignore rule names, and `devflow setup check` fails when a tracked file matches one.
- Generated code that the project decides to commit is taken out of the list in the configuration, by the developer.

### 11.2 The agent guide (`AGENTS.md`)

`AGENTS.md` is the first file an agent reads in every session. It holds the basics and points to the rest; it does not repeat what another file says. It stays short, about 100 lines at most, because every session pays for reading it.

| Part | Contents | Written by | Changed by |
|---|---|---|---|
| devflow (between two marker lines) | the rules that always hold (single agent, no commit to a permanent branch, no hand-written proof, no secrets, ask when a right is missing), the devflow commands of the daily loop, and references to the plan, `docs/session.md` and the configuration | `devflow init` | `devflow migrate` only |
| Project | what the product is, in one paragraph; language, framework and architecture in a few lines; how to start the project (added by the skeleton epic); references to `product.md`, the coding standards and the decision records | the agent, when the plan is made (6.3) | the agent proposes, the developer approves (6.7) |

Rules:
- An existing `AGENTS.md` is kept: devflow adds its own part and leaves the rest as the project part.
- Codex and OpenCode read `AGENTS.md` directly. For Claude Code, `devflow init` adds a `CLAUDE.md` with one line that imports it; an existing `CLAUDE.md` is kept and gets the line.
- `devflow plan check` and `devflow setup check` fail when a referenced file is missing. `docs/session.md` is excepted: it exists only after the first stop.
- The guide informs; it enforces nothing. The rules hold because the hooks and the commands check them (section 10).

## 12. Trackers and sync

- Supported targets: local only, GitHub, GitLab, Jira; one or several at once. First: local and GitHub.
- Order: the local file changes first, then `devflow sync` carries the change to the trackers and writes the returned numbers back.
- A change made directly in a tracker (an issue closed by hand) is never taken over silently; it is shown as a difference and the developer decides.
- **No remote at all (local only).** There are no pull requests and no tracker issues. The finishing commands (`task finish`, `epic close`, `fix ship`, `fix finish`, `release ship`, `release finish`) run the same gates and then make the merge locally, with the same merge method. This local merge by a devflow command is the only way code enters a protected branch here; a merge by hand is still blocked. The state of tasks and epics lives in the plan files alone.
- **A remote exists but cannot be reached (offline).** The work continues from the local files in the same way: commits, verify, proofs and local merges. Every step that needed the remote is recorded as "sync pending" in the plan files. When the connection is back, `devflow sync push` pushes the branches, including the protected ones that received local merges, opens and closes the issues and writes the numbers back. It first checks that the remote did not move; if it did, it stops and the developer decides. A merge into `main`, a tag and a release wait for the connection and for the developer.

## 13. Configuration

One project file, `.devflow/config.yml`, written in a small subset of YAML (keys, one level of nesting, plain values and lists; anything else is refused with its line number), names the command for every check: setup, format, lint, unused imports, compile, build, tests, architecture rules, functional tests, screen tests, full end-to-end set, secret scan, dependency scan, the coverage command, which gets the threshold (`{threshold}`) and the changed files (`{changed_files}`, each one a single word of the shell) and whose exit code alone decides, the temporary paths, the directories of generated code, the connected trackers, the limit of parallel tasks, the programs that the agent may run without a question (`run:`), the one command that prints the version of the project (`version:`) and the one that raises it (`raise_version:`, with `{version}` in the place of the number). A command that does nothing counts as no command wherever a check runs (`setup check`, the verify commands, the commit and push hooks): the whole command is `true`, `:`, `exit` or `exit 0`, or one `echo` or `printf` without `;`, `&`, `|`, `<`, `>`, `$`, a backtick, a bracket or a line break. The check writes no green row, and the message says to name a real command or to give the reason under `not_applicable`. A command that only starts with these words (`true && cargo test`) is a command. The reader of the configuration still reads such a command, so that an old project stays readable; it is refused where a check runs, and a write of the agent that sets or changes a check to one is blocked. The lines of test results are read for each kind of test: tests, functional, screen and end-to-end. The core names no language, test tool or report format. devflow compares that version with the number of a release or hotfix (6.10, 6.11) and writes it into no file itself; a project that names no command for `version:` is not stopped, and each command says that the version was not checked. The commands receive the list of changed files so that they can limit themselves. It also holds the values a project may change: the coverage threshold (default 80%, not lower), whether the task review is required (default optional; the epic review is always required), the longest epic (default two weeks, not longer) and the limit of parallel tasks (default one).

The file is part of the fingerprint. The agent may fill in a command for a step that has none; changing or removing an existing command, marking a check as not applicable, or changing one of these values, is asked by a hook and decided by the developer, so a check cannot be emptied to get green. The same holds for every change of the list `run:`, also for its first entry. An entry of the list is one program and its words, without a sign that joins or redirects commands, and it has no effect for a program that devflow decides by its own rules (git, devflow and the programs of a host). A command that does nothing (`true`, `:`, `exit 0`, a lone `echo`) is refused as a check: what does not exist in the project is marked as not applicable.

## 14. Installation and updates

devflow is configured per project: every project carries its own kit (the program, hooks, the agent skill's project part) and its own configuration, so two projects can differ in commands, rights, trackers and limits.

devflow is one program, written in Rust with the standard library only. It needs `git` on the machine, and `gh` when GitHub is connected. It runs on macOS and Linux; Windows is not supported.

- **The project's copy runs.** It lies in `.devflow/bin/devflow`. The git hooks call it, and the installed `devflow` command only finds the project and hands over to it. So every layer of a project runs the same version.
- **Git ignores the copy**, because it is built for one platform. The tracked file `.devflow/version` names the version the project runs.
- **Only a copy that devflow made itself runs.** devflow notes its hash in the git folder, where a clone or a pull brings nothing. The installed command and the git hooks compare it, and a program that came with the repository counts as missing (decision record 0002).
- **A fresh clone has no copy and no active git hooks.** The first `devflow` command there (normally `session start`, which the agent's hook calls through the installed command) puts both in place: it copies itself when it has the named version and fetches that version otherwise.
- **The git hooks lie in the git folder**, `.git/hooks`, which all branches and worktrees share, so they also work on a branch without the kit. They only call the program. A hook of the project is never changed: devflow names it and shows the lines that call devflow (decision record 0008).
- **A git hook without the copy stops** and names the command that restores it. It never lets a step through unchecked.
- **A worktree uses the copy of the main working copy**, because ignored files do not travel into a worktree.

| Command | When | What it does |
|---|---|---|
| `devflow init` | a new project, or one with code but without a plan | new install: the first commit if the repository has none, the permanent branches `main`, `develop` and `gh-pages` (created if missing), the kit, the document skeleton (`docs/`), `AGENTS.md` and `CLAUDE.md` (11.2), the configuration, the default `.gitignore` block (11.1), the git hooks and, for each agent tool that the developer names (`--agent`, or the answer to a question in a terminal), its guide file and hooks; without a choice, `CLAUDE.md` and no agent hooks. Existing agent settings of the project are kept and merged. In a repository that already has commits it works on a `kit/devflow-install` branch, and the result enters `develop` by a pull request that the developer merges. The skeleton epic follows (6.4). |
| `devflow update` | devflow itself is outdated | brings the installed devflow (the program in `~/.devflow/bin`, the one that `install.sh` put there) to the newest release, checked against its checksum. It changes no project. |
| `devflow migrate kit` | a project that already has devflow | renews only the kit in the project: the program copy, the git hooks, `.devflow/version`, skill, the agent hooks and devflow's part of `AGENTS.md`, on a `kit/<topic>` branch whose pull request the developer merges. The project's documents, plan, configuration and rights are not touched. |
| `devflow migrate all` | a project with an older layout, or one that already has a plan, issues or open branches but no devflow | the kit as above, and the project's files are brought to the current layout (plan folders, `tasks.md`, proofs, configuration). It first shows what it would change; the plan is converted only with the developer's approval. If the project has no coding standards, the agent writes them from its code and decision records (6.3), and fills in the project part of `AGENTS.md`; the developer approves both. The kit part goes through a `kit/` branch, the plan and the documents through a `docs/` branch. |

Rules:
- An older devflow refuses to init or migrate a project that a newer one wrote.
- The kit folder in a project is never edited by hand; `migrate kit` maintains it. The configuration, the project part of `AGENTS.md` and everything under `docs/` belong to the project and are never overwritten.
- `devflow init` stops on a project that already has a plan and points to `devflow migrate all`.
- After init or migrate, `devflow setup check` reports hooks, commands, rights and the references of `AGENTS.md`. For a migrated project it must be green before work continues; for a new one, at the end of the skeleton epic (6.4).

## 15. Commands

```
devflow init
devflow update
devflow migrate     kit | all
devflow status
devflow session     start | stop
devflow product     start | check
devflow release     start | check | verify | ship | finish
devflow brainstorm  new | list | close
devflow plan        new | check | show | change
devflow setup       check
devflow epic        start | check | update | review | verify | accept | close | cancel
devflow task        start | block | unblock | verify | review | finish | clean | next
devflow fix         start | verify | ship | finish
devflow secrets     scan | review | allow
devflow rights      show | grant | revoke
devflow sync        status | push
devflow hook        <event>            (called by the hooks only)
```

The developer does not type these commands through the day. They run in three ways:

| Triggered by | When | Commands |
|---|---|---|
| A hook, by itself | on a git or session event | the commit checks and `secrets scan` (commit), the task-level checks (push), `session start` and `session stop`, the task update after a merge |
| The agent, as the next step of the flow | when the step before it is done; without asking if the right is granted, otherwise after asking | `status`, `product`, `brainstorm`, `plan`, `setup check`, `epic start`, `check`, `update`, `review`, `verify` and `close`, every `task` command, `fix start`, `verify` and `finish`, `fix ship` for a release fix, `release check`, `start`, `verify` and `finish`, `secrets review`, `sync` |
| The developer | only at a decision | `init`, `update`, `migrate`, `epic accept`, `epic cancel`, `release ship`, `fix ship` for a hotfix, `rights grant` and `revoke`, `secrets allow`; and the approvals that the agent's commands ask for (plan, tasks of an epic, plan changes, manual criteria) |

A step the agent forgets is caught by the Stop hook and by the next gate, which refuses without the proof.

Everywhere: `check` inspects files and rules and is fast; `verify` runs checks and tests and writes proof. The one exception is `devflow setup check`, which runs every configured command once.

## 16. What devflow does not do

- It does not stop bad intent. An agent with a shell could forge a file; devflow prevents accidents and shortcuts, and the finishing commands recheck the proof against the code for that reason.
- It has no CI server. Everything runs on the developer's machine. A CI can be added later by calling the same `verify` commands.
- It cannot measure whether a document is good, only that the task decided which documents it affects.
- It does not judge the product idea. The agent objects; the developer decides.

## 17. Decisions

**Taken (2026-12-21)**
1. Parallel tasks: the default limit is one open task; a project may raise it in its own configuration.
2. Installation: `devflow init` (new install), `devflow update` (devflow itself), `devflow migrate kit | all` (a project that already has it). Everything is configured per project (section 14).
3. From the old kit these parts are kept: linking criteria to test results, the git hooks, the secret and privacy scans. Existing projects move to the new layout with `devflow migrate all`.
4. Quality defaults, the same for every project unless it tightens them: coverage 80% on changed code; the review is optional per task and required per epic; an epic lasts two weeks at most; the dependency scan and the tests of the critical core run at every epic close (medium QA), not on every commit. There are no separate risk levels.
5. Branches: every project has `main`, `develop` and `gh-pages`; direct commits and pushes to them are blocked by the git hooks; code reaches them only by a merged pull request, or without a remote or a connection by the local merge of a devflow command (section 12). Tasks merge into the epic branch, the epic into `develop` (5.1).
6. Releases and hotfixes follow git flow (6.10, 6.11).
7. A commit made by an AI agent carries the tag `AI-<vendor>-<model>`.
8. There is no standing maintenance epic. A bug becomes a task of the open epic or a small epic of its own; an urgent one is a fix epic with a single branch (6.6, 6.11).
9. QA before a merge: an epic enters `develop` after the medium QA; every merge into `main`, a release or a hotfix, comes after the full QA.
10. The developer approves the tasks and criteria of an epic once, at its start. The epic review comes before the medium QA. The fingerprint leaves out the whole `docs/` folder, `AGENTS.md` and `CLAUDE.md`.
11. Rights are enforced only where an agent adapter exists; elsewhere only the quality gates apply.
12. The install is stage 0: `devflow init` comes before the product document. The skeleton is the first normal epic; inside it a skipped step does not stop a task, and `devflow setup check` closes that gap at its end.
13. `devflow init` writes a default `.gitignore` block: devflow's own files, the per-machine files of the agent tools, Node.js, build output, caches, generated code, secrets (11.1).
14. Sessions: `devflow session stop` writes `docs/session.md`, ignored by git; `devflow session start` continues from it (6.12).
15. The secret scan at a commit has two passes over code and documents: the scanner, and the agent's recorded reading on an agent's commit. Only the developer releases a finding.
16. An open epic is changed with `devflow epic update` and dropped with `devflow epic cancel`. A fix epic has its own commands (`devflow fix ...`). The manual criteria of a spike are answered when its task finishes.
17. Without a remote, or offline, the work continues from the local files: the devflow command makes the merge locally, and `devflow sync push` catches up later (section 12).
18. The configuration is `.devflow/config.yml`. It is part of the fingerprint, and an existing check command changes only by the developer's decision. Kit changes travel on a `kit/` branch that the developer merges.
19. Statuses follow one cycle (`planned`, `in_progress`, `blocked`, `verified`, `accepted`, `completed`, `cancelled`); only commands write them, and a status falls back when its proof no longer fits the code (section 11).
20. The agent writes the coding standards by itself once the language, the framework and the architecture are decided, and the developer approves them with the plan. What a tool can measure goes into the tool, not into the text (6.3).
21. Every project has a short `AGENTS.md` with the basics and references. devflow maintains its own part; the project part changes only with the developer's approval (11.2).
22. The proof of a task is valid for the code it was merged with; the medium QA runs the tests of every criterion again on the final code of the epic (6.8, section 8).
23. An epic is set to `completed` on its own branch just before the merge, and the status counts only with the merge that git shows (6.8, 6.11).
24. A check that a project does not have is marked "not applicable" with a reason, by the developer only (6.4, section 13).
25. Commands are run by hooks and by the agent; the developer runs only the commands of a decision (section 15).
26. devflow is one program in Rust with the standard library only, no crates. Git and GitHub are reached through the `git` and `gh` commands. It runs on macOS and Linux; Windows is not supported (section 14).
27. The program copy of a project lies in `.devflow/bin/` and is ignored by git; the tracked `.devflow/version` names its version (section 14).
28. The configuration is a small subset of YAML; test results are the plain lines `passed|failed|skipped <test>`; the coverage command gets `{threshold}` and `{changed_files}` and its exit code decides; the core reads no report format and names no tool of a language (section 8, section 13).
29. GitHub belongs to the first release, 0.1, and is built right after the task loop (section 12).
30. After the field test of 0.3.0 (`docs/brainstorm/2026-12-28-field-test.md`): criteria of an epic have IDs and proof (6.5, 6.8); an approval needs a question of the hook or the developer's terminal, and the programs of `run:` are not asked (section 9); `release start` raises the version with a command of the project (6.10). These rules are built in release 0.4.0.

**Still open**
- none
