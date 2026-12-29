# E25 release-path: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E25-T01-C2 [epic]: ..., and one
that no test can prove E25-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E25-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 base-of-the-branch
status: completed | issue: github#381 | branch: feature/E25-T01-base-of-the-branch | pr: #382 (5f8297f) | depends: none
Goal: A fix epic is approved and reviewed against the branch it was cut from.
- [x] E25-T01-C1: After a release whose merge commit on `main` is not in `develop`, `epic start --approved` on a new hotfix records the approval as the first commit of the branch.
- [x] E25-T01-C2: On a release fix it does the same, while the release branch holds the commit with the release notes.
- [x] E25-T01-C3: A branch with a commit of its own is still refused, and the message names the base of this branch (`main`, `release/<version>` or `develop`) in its `git reset --soft`.
- [x] E25-T01-C4: `epic review` on a fix epic names the changes since its own base, not since `develop`.
Out of scope: what `release finish` merges back
Documents: docs/commands.md

## T02 agent-cuts-a-release
status: completed | issue: github#383 | branch: feature/E25-T02-agent-cuts-a-release | pr: #384 (64f92db) | depends: T01
Goal: The agent runs `release start`, and notes that are there already do not end in a raw error.
- [x] E25-T02-C1: `release start` with the mark of an agent and its tag cuts the branch and commits the notes, without a secret review before it.
- [x] E25-T02-C2: A secret in the text of the notes still stops the commit, and the branch and the file are taken back.
- [x] E25-T02-C3: A commit of an agent that devflow did not make is still refused without the review.
- [x] E25-T02-C4: When `docs/releases/<version>.md` is in `develop` already, `release start` stops before it cuts the branch, says that devflow writes this file and names what to do with it.
Out of scope: raising the version (E26)
Documents: docs/commands.md

## T03 setup-in-the-copies
status: completed | issue: github#385 | branch: feature/E25-T03-setup-in-the-copies | pr: #386 (9b0fcba) | depends: T02
Goal: Every copy that runs commands of the project has the packages that its own code names.
- [x] E25-T03-C1: `release verify` and the full QA of `fix ship` run `setup:` before the checks every time, and a setup that fails makes the QA red.
- [x] E25-T03-C2: `epic verify` runs `setup:` again when the content of its copy changed since the last run, and not when it is the same.
- [x] E25-T03-C3: The copies in which packages are built, and those in which `release finish` and `fix finish` try the merge, run `setup:` first.
- [x] E25-T03-C4: The workflow of the GitHub adapter runs `setup:` before the build, and the file in this repository is equal to it.
Out of scope: the copy of the commit hook, which keeps its rule
Documents: docs/commands.md, docs/forge-adapters.md

## T04 copies-outside-the-project
status: completed | issue: github#387 | branch: feature/E25-T04-copies-outside-the-project | pr: #388 (d723946) | depends: T03
Goal: No tool finds the installed packages of the working copy from a copy of devflow.
- [x] E25-T04-C1: Every copy lies outside the folder of the project, in a place of its own for each project and each worktree.
- [x] E25-T04-C2: In a project whose check needs an installed package that `setup:` does not install, `release verify` and `epic verify` are red, although the working copy has the package.
- [x] E25-T04-C3: The copies of an older devflow in the git folder are removed, and git lists no worktree for them any more.
- [x] E25-T04-C4: A decision record names the place, why it was chosen, and what stays behind when a project is deleted.
Out of scope: a cleanup of copies of projects that no longer exist
Documents: docs/architecture/adr/, docs/commands.md

## T05 packages-from-one-place
status: completed | issue: github#389 | branch: feature/E25-T05-packages-from-one-place | pr: #390 (68d3736) | depends: T04
Goal: The published packages are built in one place, the one that the developer chose.
- [x] E25-T05-C1: The workflow starts by hand or by `release ship` only; a pushed tag does not start it.
- [x] E25-T05-C2: With the answer `here`, `release ship` starts no run, and the files of the release are the ones it built.
- [x] E25-T05-C3: With the answer `host`, `release ship` starts the run and waits for the run it started, not for an older one of the same tag.
- [x] E25-T05-C4: After a failed run the same command starts a new one, and no second tag or release is made.
- [x] E25-T05-C5: `migrate kit` renews a workflow file that an older devflow wrote, and leaves one that the developer changed as it is and names it.
Out of scope: a real run on GitHub, which the release 0.4.0 brings
Documents: docs/commands.md, docs/forge-adapters.md, docs/plan/debts.md

## T06 one-task-for-a-release-fix
status: completed | issue: github#391 | branch: feature/E25-T06-one-task-for-a-release-fix | pr: #392 (fd492b6) | depends: T05
Goal: A release fix begins with one task that can be proven, and its messages name steps that exist.
- [x] E25-T06-C1: `fix start --release` writes one task that lists every failure of the full QA.
- [x] E25-T06-C2: Its message says that the criterion must name the cause and needs a test or `[manual]`, and that the task is split when the failures have more than one cause.
- [x] E25-T06-C3: After the approval of a fix epic the next step is the red test and `fix verify`, not `task start`.
- [x] E25-T06-C4: `fix ship` of a release fix pushes the release branch when the host does not have it yet, instead of naming `release ship`.
- [x] E25-T06-C5: `sync status` names an open fix epic, and the full QA of a hotfix names `fix ship` as the next step.
Out of scope: finding the common cause of the failures
Documents: docs/commands.md

## T07 typed-ahead-input
status: completed | issue: github#393 | branch: feature/E25-T07-typed-ahead-input | pr: #394 (daa07e5) | depends: T06
Goal: Only what is typed after a question answers it.
- [x] E25-T07-C1: In a terminal, `yes` and `here` that were typed while the full QA ran do not answer the questions of `fix ship`; the command waits for a new answer.
- [x] E25-T07-C2: The same holds for every other question in which the developer decides: `release ship`, `epic accept`, `task finish` and `rights`.
- [x] E25-T07-C3: The terminal is in its old state after the question, also when the command is stopped with Ctrl-C.
Out of scope: questions of `init`
Documents: none

## T08 field-run
status: completed | issue: github#395 | branch: feature/E25-T08-field-run | pr: #396 (e3eb3e0) | depends: T07
Goal: The path of a release is walked once more in the container of the field test, with the devflow of this epic.
- [x] E25-T08-C1 [manual]: In the container a release, a release fix and a hotfix with an open epic beside it go from start to end without a git command by hand; the log is shown to the developer.
- [x] E25-T08-C2 [manual]: G15, G17, G18, G19, G20, G21, G23, G24, G30 and G31 are tried again there, and the result of each is written into the field test note.
Out of scope: the findings of the other epics
Documents: docs/brainstorm/2026-12-28-field-test.md

## T09 one-builder
status: completed | issue: github#398 | branch: feature/E25-T09-one-builder | pr: #397 (891f537) | depends: T08
Goal: The packages of a release that were built here are not replaced by a run of the host that still builds.
- [x] E25-T09-C1: When an earlier run of the host for the tag still builds, `release ship` with `here` uploads nothing and names the run and the two ways on: wait until it ends, or cancel it on the host.
Out of scope: stopping the run on the host
Documents: docs/commands.md

## T10 linux-run
status: completed | issue: github#399 | branch: feature/E25-T10-linux-run | pr: #400 (a2ab7ef) | depends: T09
Goal: The checks of the epic pass on Linux too, and a devflow that was killed while it wrote a file does not stop the next one.
- [x] E25-T10-C1: In a test project without a name for commits, git refuses a commit on macOS as it does on Linux, so a test that lacks the name fails on both.
- [x] E25-T10-C2: When a killed run left a half-written file of devflow behind, the next `epic verify` runs to its end and writes the proof.
Out of scope: removing what a killed run left behind
Documents: none
