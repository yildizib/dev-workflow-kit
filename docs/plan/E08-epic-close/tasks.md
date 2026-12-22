# E08 epic-close: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E08-T01-C2 [epic]: ..., and one
that no test can prove E08-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E08-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 epic-review
status: completed | issue: github#202 | branch: feature/E08-T01-epic-review | pr: local (9ac057e) | depends: none
Goal: The review of an epic is recorded for the code it read, and a finding has a place to go.
- [x] E08-T01-C1: `devflow epic review` shows what the review has to read: the changes of the epic against `develop`, the criteria, the out-of-scope list and the coding standards.
- [x] E08-T01-C2: `devflow epic review clean` and `devflow epic review finding open|fixed|debt <what>` record the result in `proofs/epic.md` for the fingerprint of the code; a debt is added to `docs/plan/debts.md`.
- [x] E08-T01-C3: A review recorded for older code is out of date, and the epic does not close with it.
- [x] E08-T01-C4: The gate before it stops while a task or a cleanup is open, and names it.
Out of scope: the medium QA (T02)
Documents: README (epic close)

## T02 epic-verify
status: completed | issue: github#203 | branch: feature/E08-T02-epic-verify | pr: local (6f8593c) | depends: T01
Goal: The medium QA runs on a frozen copy of the epic branch and leaves a proof with a demo.
- [x] E08-T02-C1: `devflow epic verify` runs every check command and the tests of all task criteria on a frozen copy of the epic branch, and a failed check is named.
- [x] E08-T02-C2: Every `[epic]` criterion must have turned green, and the coverage threshold holds on the code the epic changed.
- [x] E08-T02-C3: `proofs/epic.md` lists every criterion with its result and carries the fingerprint, and a demo part that says how to start it and what was tried.
- [x] E08-T02-C4: A red result names the failures so they can become tasks of the epic.
Out of scope: the acceptance (T03)
Documents: README (epic close)

## T03 epic-accept
status: completed | issue: github#204 | branch: feature/E08-T03-epic-accept | pr: local (649cdf5) | depends: T02
Goal: Only the developer accepts an epic, for the code that was verified.
- [x] E08-T03-C1: The `[manual]` criteria that are still open are asked, and only the developer answers them.
- [x] E08-T03-C2: `devflow epic accept` is the developer's step: a command of the agent is refused, and without a terminal that asks nothing changes.
- [x] E08-T03-C3: It refuses an epic without a current review or without a green verify, and the acceptance is recorded for the fingerprint.
Out of scope: the merge (T04)
Documents: README (epic close)

## T04 epic-close
status: completed | issue: github#205 | branch: feature/E08-T04-epic-close | pr: local (b2ba321) | depends: T03
Goal: An accepted epic is merged into `develop` as one unit and its branch is cleaned up.
- [x] E08-T04-C1: `devflow epic close` stops when the proof or the acceptance does not match the code, and names what to run again.
- [x] E08-T04-C2: It takes the current `develop` in; when that brings code, review, verify and acceptance are asked again.
- [x] E08-T04-C3: It sets the epic to `completed` in `plan.md` as the last commit, touching only the plan folder.
- [x] E08-T04-C4: It merges into `develop` with a merge commit, by pull request with GitHub and locally without, closes the epic issue and cleans up the branch.
- [x] E08-T04-C5: `devflow status` reports an epic that says `completed` without a merge.
Out of scope: releases
Documents: README (epic close)

## T05 epic-cancel
status: completed | issue: github#206 | branch: feature/E08-T05-epic-cancel | pr: local (b264644) | depends: T04
Goal: An epic can be cancelled without losing what was merged.
- [x] E08-T05-C1: `devflow epic cancel` shows the merged tasks, the open tasks, the branches and the issues.
- [x] E08-T05-C2: When merged work should stay, the remaining tasks are cancelled with `devflow epic update` and the epic closes the normal way with the smaller scope.
- [x] E08-T05-C3: A cancellation is the developer's step and is recorded in `plan.md` and in the change log.
Out of scope: deleting merged code
Documents: README (no change: the overview names no single command), docs/commands.md
