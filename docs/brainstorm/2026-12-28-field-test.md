# field-test

Status: planned as E25, E26, E27, E28, E29 (2026-12-28)

## Question

Can a solo developer take a product that is not written in Rust from the idea to a release and a hotfix with devflow 0.3.0, without a way out by hand? What has to change where the answer is no?

## What we know

**The test (2026-12-28).** devflow at 9256cdd, built in a Docker container without network. Product: a small command-line tool in TypeScript (Node 24). GitHub was a stand-in for `gh` that merges for real in a local origin and runs the steps of the release workflow. Reached: v0.1.0, v0.1.1 (a hotfix while an epic was open), v0.2.0, one cancelled epic. It took several ways out by hand, above all for the release fix and the hotfix.

**Limits.** The stand-in proves no delays, branch protection, rights or runners of GitHub. The hooks got events in the format of Claude Code, not a real session. One person played the developer and the agent.

**This repository is in the state of G23 too:** the merge commit of release 0.3.0 on `main` (6880e24) is not in `develop`. Until 0.4.0 a hotfix needs a pull request from `main` into `develop` first.

**Findings, high**

| ID | Finding |
|---|---|
| G01 | `trackers: github` cannot be committed before the first check commands exist. |
| G03 | A task name with spaces passes every check and fails at `task start`. |
| G05 | The results of the functional, screen and end-to-end checks are never read, so only `tests` can prove an `[epic]` criterion. |
| G15 | The agent can never run `release start`: its commit asks for a secret review, and everything is rolled back before one can be made. |
| G17 | `release verify` never runs `setup:`. A Node project passes by accident, with the `node_modules` of the folder above. |
| G19 | The approval of a release fix is refused, and the advice (`git reset --soft develop`) leads to a pull request that cannot be merged. |
| G21 | With packages built "here" the pushed tag starts the workflow too, and its packages replace the ones the developer saw. |
| G23 | After a release made by devflow no hotfix can be approved. The advice stages unreleased work as deleted. |

**Findings, medium**

| ID | Finding |
|---|---|
| G04 | Every approval is asked twice, before and after the secret review. |
| G07 | The hook knows `cargo` but not `npm`, `npx` or `node`: asked every time in Claude Code, blocked in Codex and OpenCode. |
| G11 | A document that was not updated is only noticed by `task finish`, and correcting it makes the proof invalid. |
| G13 | After the last epic no branch is right for raising the version. |
| G14 | The release workflow only comes with `migrate kit`, and nothing says that it is missing. |
| G16 | The agent merges a `kit/` branch into `develop` without a question. |
| G18 | One cause in the full QA gives one task for each red check, with criteria that no test can prove. |
| G24 | What is typed during the full QA answers the question "Ship?". |
| G27 | The criteria of the epic itself are never checked and not shown at the acceptance. |
| G28 | A task that depends on a cancelled one is blocked, and `epic check` does not say so. |
| G29 | A `docs/` branch brings code into `develop` without a task, a proof or tests; locally also by a fast-forward. |
| G30 | `release start` fails with a raw error when the release notes exist. |
| G31 | The copy of `epic verify` keeps old dependencies. |
| G32 | Checks that do nothing (`true`) are green. |
| G33 | Without the hook of a tool the agent can record an approval of the developer by itself. |

**Findings, low**

| ID | Finding |
|---|---|
| G02 | The next step after a dropped topic contradicts the rule for closing a planned one. |
| G06 | The hook says that `config.yml` cannot be read, but not which line is wrong. |
| G08 | After a failed command the hook still says that a step is done. |
| G09 | The line of `setup:` in the output of `epic verify` has no name. |
| G10 | The demo of `epic accept` leaves `setup:` out. |
| G12 | `status` shows the verify run of an epic that is closed. |
| G20 | Messages of a fix epic name steps that do not exist for it. |
| G22 | `release finish` is asked as a step of the developer, but section 15 gives it to the agent; merged `docs/` and `kit/` branches stay on the remote. |
| G25 | Nothing says how `develop` gets into an open epic, and the plain merge of the agent stops half way. |
| G26 | The issue of a started task is lost when its first commit is missing. |

**What worked well.** The task loop, work without a connection with one `sync push` afterwards, the locks on criteria, proofs, status and hooks, the version check, the resume of a failed ship, the secret scanner.

## Options

**When**
1. A hotfix 0.3.1 for the release path, the rest in 0.4.0. Opens the hotfix path sooner, costs a second release round.
2. Everything in 0.4.0. Chosen by the developer.
3. Only 0.3.1, the rest as debts. Leaves the first day and Node projects broken.

**Criteria of an epic (G27)**
1. `epic accept` asks for each one. No proof but the attention of the developer.
2. An ID for each, and a test or `[manual]`. Chosen by the developer: the strongest guard.
3. Only show them. Easy to overlook.

**Approvals without a hook (G33)**
1. The hook leaves a mark when it asks, and the command of an agent needs that mark. Chosen: the flow in Claude Code stays the same. The mark stops an accident, not an agent that forges it.
2. Every approval only in the developer's own terminal. Strongest, but the developer types each one.
3. Only document the gap.

**Commands without a question (G07)**
1. The approved check commands, and a list `run:` that the developer keeps. Chosen: works for every language.
2. Only the exact check commands. A single test file would still be asked.
3. Rules for each language in devflow. The core would have to know every tool.

**Raising the version (G13)**
1. `release start` runs a command of the project. Chosen: devflow still knows no build tool. It softens the decision of E21, that devflow raises no version.
2. A task of the last epic by rule. When it is noticed late, one line needs a whole epic.

## Open questions

- [x] Which release carries the fixes? 0.4.0, no hotfix.
- [x] How are the criteria of an epic guarded? With an ID and a test or `[manual]`. Epics that are approved already stay valid as they are.
- [x] Who may record an approval? The agent only after the hook asked; otherwise the developer in a terminal.
- [x] Which commands run without a question? The approved checks and the list `run:`.
- [x] Who raises the version? `release start`, with the command `raise_version:` of the project; for a hotfix after its approval.
- [x] What may a `docs/` branch change? Files under `docs/`, Markdown files and `.gitignore`; everything else is code.

## Direction

Five epics in release 0.4.0, one after the other. The release path comes first, because it blocks. The reports of all kinds of tests (E27) come before the criteria of an epic (E28), which are mostly proven by functional tests. Every fix starts with a red test that repeats the finding. At the end all 33 findings are tried again in the container.

## Rough tasks

- **E25 release-path** (G15, G17, G18, G19, G20, G21, G23, G24, G30, G31): the approval compares with the base of the branch; the commits of devflow need no reading by the agent; `setup:` in the copies, which move out of the project folder; packages from one place; one task for a release fix; clean input before "Ship?"; existing release notes.
- **E26 first-day** (G01, G03, G13, G14): branch names from task names; the tracker in `init`; the missing workflow in `setup check`; `raise_version:`.
- **E27 any-language** (G05, G06, G07, G09, G10): reports of all kinds of tests; the list `run:`; the messages around `config.yml` and `setup:`.
- **E28 gates** (G04, G16, G27, G29, G32, G33): criteria of the epic; the mark of an approval; `kit/` merges; code on `docs/` branches; checks that do nothing.
- **E29 loose-ends** (G02, G08, G11, G12, G22, G25, G26, G28): the rest, and all 33 findings tried again.

## Second walk: the release path with E25 (2026-12-29)

The same container and the same product, with the devflow of the branch of E25-T08, which reports itself as 0.3.0. Walked: release 0.3.0 with a release fix, the hotfix 0.3.1 and the hotfix 0.3.2, both beside the open epic E10, which went on afterwards.

| ID | Result | What was seen |
|---|---|---|
| G15 | fixed | The agent ran `release start 0.3.0`; the commit of the notes was made without a review loop. |
| G17 | fixed | Without `node_modules` in the working copy and without the workaround of the project, `release verify` ran `setup` in a copy outside the project, and every check was green. |
| G18 | fixed | Three red checks with one cause gave one task without a criterion; `epic check` refused it until the cause was written. |
| G19 | fixed | The approval of the release fix was recorded at the first try, and `fix ship` squashed it into the release branch. |
| G20 | fixed | The messages name the red test and `fix verify`, and `fix ship` pushed the release branch that the host did not have. |
| G21 | fixed | The published packages have the checksums that the developer saw, and the pushed tag started no run. |
| G23 | fixed | With a `main` that is not in `develop`, both hotfixes were approved beside an open epic. |
| G24 | fixed | `yes` and `here`, typed during the full QA, answered nothing; the questions waited for new input. |
| G30 | fixed | With existing notes `release start` says that devflow writes the file, and names the commands that move it away. |
| G31 | fixed | After a change of `package-lock.json` the copy of `epic verify` was made without the old `node_modules`. |

**A new fault, corrected in E25-T08.** The agent could not run `fix finish`: its commit had no `AI-` line, so the hook refused it, and `plan.md` stayed staged, which stopped the developer too. The hotfix 0.3.1 therefore needed one `git reset` and the corrected devflow in its last step. The hotfix 0.3.2 was then walked from start to end with the corrected devflow, without a way out by hand.

**Git commands outside devflow.** Release 0.3.0, its fix and hotfix 0.3.2 needed none but the commits, pushes and switches of the daily work. Two came before that: the developer deleted an old `kit/devflow-update` on the remote (first point below), and the agent moved the notes away as G30 says.

**New observations, not corrected yet.** Candidates for E29:

- A `kit/devflow-update` that was squash-merged and left on the remote blocks the next `migrate kit`.
- The hook stops the agent's `git push origin --delete <branch>` for every branch as "a push to a permanent branch".
- `fix start` writes the release of a hotfix into `plan.md` without blank lines.
- `epic start --approved` trusts an `Issue: github#N` that was written by hand, also when it does not exist.
- The demo of `fix verify` says that the review is not complete, although the review comes after it.
- `status` names `epic close` for a fix epic whose `fix finish` stopped half way.
- `main` keeps `in_progress` for a shipped hotfix until the next release, because `completed` is written after the merge.
- A message of `release finish` still names the epic E13 of devflow itself.
- A second build of devflow with the same version does not renew the copy of a project; this concerns only the work on devflow.

The limits of the first test hold here too: the host was a stand-in, and one person played the developer and the agent.

## Third walk: a Node project with E27 (2026-12-29)

The project `subtrack` of the first walk (TypeScript, npm, Node 24) got the devflow of E27 (T01 to T07) in the same container without a network. Its open epic was then walked to its end. The checks run through npm; a test reporter of 15 lines writes the line of each test, and a script of 22 lines passes the threshold and the changed files to the coverage of Node.

| ID | Result | What was seen |
|---|---|---|
| G05 | fixed | `tests` ran the unit tests only. The two `[epic]` criteria stayed open at `task verify`, and the lines of `functional` proved them at `epic verify`: red with the name of the test at first, green after the correction. |
| G06 | fixed | A wrong key in `config.yml` was asked with its line, its name and the known keys. |
| G07 | fixed | The commands of the checks and those of `run:` (`npm run`, `npx prettier`) ran without a question. `npm install`, `node x.mjs` and the `curl` of a chain were still asked. |
| G09 | fixed | The first line of the output of `epic verify` is `setup            passed`. |
| G10 | fixed | The demo names the command of `setup:` before the build. |

`epic verify` stopped at the red `functional` and wrote `end_to_end` and `coverage` as `not run`. The red test was a fault of the test itself; it was corrected in a task of its own.

**New observation, not corrected yet.** A project that still has `results:` cannot go on with its open epic: `task start` refuses the old configuration, and refuses the corrected one too, because it is not committed. The way out was a `docs/` branch with the new configuration and scripts, and then `develop` merged into the epic. The message names what to take out, but not this way. E28 closes `docs/` branches for code (G29), so the way has to stay open there or another one has to be named.

## Fourth walk: the gates with E28 (2026-12-31)

The container of the first walk was gone, so a new one was set up in the same way: devflow of E28 (T01 to T09, a01975b) built for Linux, and run in a Node 24 container without a network. The product was a new small Node project of the same kind: `subtrack total <file>` prints the sum of a file of prices, with the test runner of Node and a reporter of seven lines that writes `passed <test>` or `failed <test>`. The hooks got events in the format of Claude Code, and the steps of the developer ran in a terminal made by `script`. One epic was walked from `init` to `epic accept`.

| ID | Result | What was seen |
|---|---|---|
| G04 | fixed | The approvals of the product, the plan, the epic and a change of the epic were each asked once by the hook, and the command of the agent then ran with the mark, through its own commit. A second run of the same approval was refused: the mark was used up. A commit was asked only for the missing right `git:commit`, not for the approval. |
| G16 | fixed | `git merge kit/devflow-install` and `git pull . kit/devflow-install` on `develop` were asked, and so was `gh pr merge` when its branches were not known. |
| G27 | fixed | `epic check` named the criterion without an ID, the ID of another epic, the one that stood twice, the ID of a task and the mark `[epic]`, each with its line. After the approval a changed criterion was refused until `epic update --approved` recorded it. `epic verify` wrote `E01-C1 [epic] empty` and stopped the proof, and after a task with a test that carries `E01-C1` it was green. The demo listed every criterion of the epic, and `epic accept` asked `E01-C2 [manual]`: no was refused, yes went into the proof. |
| G29 | fixed | A commit with `src/idea.js` on `docs/idea` was refused with the file named; the same commit made past the hook was refused at the push. The agent's `update-ref`, `branch -f`, `checkout -B`, `switch -C`, `fetch .` and `push .` into `develop`, and on `develop` `merge`, `merge --ff-only`, `reset --hard`, `cherry-pick` and `pull . docs/idea`, were all blocked. `git switch develop` and `git log` passed. |
| G32 | fixed | The commit of `format: true`, `lint: exit 0` and `unused_imports: echo` was refused, naming each and `not_applicable`; `setup check` wrote them as no command. The agent's edit to `format: true` was blocked, and its first `tests: npm test` and `setup: npm install` were asked. |
| G33 | fixed | The agent's edit and redirection that turn `Status: draft` into `Status: accepted (<date>)` were blocked, and so were `>|`, `cd .git && >` and `touch` of `.git/devflow/rights`; `sort -o` into it and `sed -i` were asked. `devflow product check --approved` without a question of the hook was refused. |

The log is kept outside the repository and was shown to the developer.

**New observations, not corrected yet.**

- After `epic verify` stopped at an empty criterion, `devflow status` says "Not verified" and, in the next line, that the epic is ready to close.
- The demo in `proofs/epic.md` is written by `epic verify`. At `epic accept` it still said that the review was missing after the review had been recorded, and it still showed `E01-C2 [manual]` as open after the yes, while the table above it holds the yes.
- An edit to `Status: accepted` without a date passes the hook without a decision. It is no approval: `product check` refuses it as an unknown status.
