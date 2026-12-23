# E13 fix: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E13-T01-C2 [epic]: ..., and one
that no test can prove E13-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E13-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->
## T01 fix-start-hotfix
status: completed | issue: github#281 | branch: feature/E13-T01-fix-start-hotfix | pr: #282 (5c07ae8) | depends: none
Goal: A hotfix epic is open on its own branch, cut from `main`, beside the open epic.
- [x] E13-T01-C1: `devflow fix start <topic>` takes the next free epic ID from the plan on `develop`, cuts `hotfix/E<ID>-<topic>` from `main`, writes `epic.md` and `tasks.md` frames, and adds the epic to `plan.md` on that branch in a release of its own, the next patch version after the last tag.
- [x] E13-T01-C2: It works while another epic is open, which stays as it is, and refuses a second fix epic while one is open, a topic that is not a plain word, and a project without a tag or without `main`.
Out of scope: the release fix (T02)
Documents: docs/commands.md (a part `fix`)
## T02 fix-start-release-fix
status: completed | issue: github#283 | branch: feature/E13-T02-fix-start-release-fix | pr: #284 (61fbb3c) | depends: T01
Goal: The failures of a full QA run become one fix epic cut from the release branch.
- [x] E13-T02-C1: `devflow fix start <topic> --release <version>` cuts the fix branch from `release/<version>` and writes one task for each failed check of the proof that `devflow release verify` wrote, with the epic in the release it fixes.
- [x] E13-T02-C2: It refuses a release with no release branch, with no proof, or with a proof that is green.
Out of scope: shipping the fix (T05)
Documents: docs/commands.md (`fix`)
## T03 fix-verify
status: completed | issue: github#285 | branch: feature/E13-T03-fix-verify | pr: #286 (b021880) | depends: T01
Goal: A fix epic is checked like a task and is ready for its review.
- [x] E13-T03-C1: `devflow fix verify` runs the task-level checks on the fix branch, runs the tests of the criteria, and writes the proof of the epic; a red check or a criterion without a test is named.
- [x] E13-T03-C2: `devflow epic review` works on a fix branch and the proof and the review are for the same code; there is no medium QA and no acceptance step for a fix epic.
Out of scope: the red test as the first commit is a rule of the developer, not checked
Documents: docs/commands.md (`fix`)
## T04 fix-ship-hotfix
status: completed | issue: github#287 | branch: feature/E13-T04-fix-ship-hotfix | pr: #288 (03cd1a1) | depends: T03
Goal: A verified hotfix reaches `main` with its tag and its release.
- [x] E13-T04-C1: `devflow fix ship <version>` for a hotfix refuses without the review, a green proof, a version that is the next patch after the last tag, and a green full QA for exactly this code; the answer of the developer in a terminal of their own is required.
- [x] E13-T04-C2: It writes the release notes as one commit by devflow, opens the pull request into `main` and merges it with a merge commit, sets the tag, builds the packages and publishes the release, as `release ship` does.
Out of scope: the release fix (T05)
Documents: docs/commands.md (`fix`)
## T05 fix-ship-release-fix
status: completed | issue: github#289 | branch: feature/E13-T05-fix-ship-release-fix | pr: #290 (fbaaa43) | depends: T03
Goal: A verified release fix is merged into the release branch.
- [x] E13-T05-C1: `devflow fix ship` for a release fix refuses without the review and a green proof, opens the pull request into `release/<version>` and merges it with a squash after the answer of the developer in a terminal of their own.
- [x] E13-T05-C2: After the merge it writes `completed` for the epic, closes its issue, deletes the fix branch, and says that `devflow release verify` runs again on the release branch.
Out of scope: the full QA itself, which `release verify` runs
Documents: docs/commands.md (`fix`)
## T06 fix-finish-hotfix
status: completed | issue: github#291 | branch: feature/E13-T06-fix-finish-hotfix | pr: #292 (bfbb469) | depends: T04
Goal: A shipped hotfix comes back into `develop` and its branch goes.
- [x] E13-T06-C1: `devflow fix finish` for a hotfix runs the checks of a task on the merge into `develop`, writes `completed` on the fix branch, opens the pull request into `develop`, merges it with a merge commit and closes the issue with that merge.
- [x] E13-T06-C2: It deletes the fix branch locally and on the remote only after both pull requests are merged, keeps the tag, and does not call the fix finished before.
Out of scope: pages
Documents: docs/commands.md (`fix`)
## T07 fix-rights-and-status
status: completed | issue: github#293 | branch: feature/E13-T07-fix-rights-and-status | pr: #294 (73b345c) | depends: T01
Goal: The agent and the developer see the fix epic where they expect it.
- [x] E13-T07-C1: `devflow status` shows an open fix epic beside the open epic, and the agent may run `fix start` and `fix verify`, while `fix ship` and `fix finish` are the developer's.
- [x] E13-T07-C2: The hooks apply to a fix branch as to an epic branch: messages start with its epic ID, a push needs the checks, and the open epic is not mistaken for the fix epic.
Out of scope: the rights of other tools
Documents: docs/commands.md (`fix`), docs/devflow-product-plan.md (no change: 6.11 already matches)
