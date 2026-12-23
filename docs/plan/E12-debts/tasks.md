# E12 debts: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E12-T01-C2 [epic]: ..., and one
that no test can prove E12-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E12-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 close-done-issues
status: completed | issue: github#223 | branch: feature/E12-T01-close-done-issues | pr: #224 (b80eec4) | depends: none
Goal: `sync push` closes the open issue of every task that the plan says is completed.
- [x] E12-T01-C1: `devflow sync push` closes the GitHub issue of a completed task that is still open there, whatever its `pr:` says: `pending (local …)`, `local (…)` or a pull request.
- [x] E12-T01-C2: An issue that is closed already is left alone, and the issue of a task that is not completed stays open.
- [x] E12-T01-C3: After it, `devflow sync status` says that the plan and GitHub agree, also for the tasks whose issues the same push opened.
Out of scope: reopening an issue, other differences that `sync status` shows
Documents: docs/commands.md (`sync push`), docs/plan/debts.md

## T02 verify-code
status: completed | issue: github#225 | branch: feature/E12-T02-verify-code | pr: #226 (2338e9d) | depends: none
Goal: The result of the last `epic verify` says which code it is for, and `status` tells whether that is the code of now.
- [x] E12-T02-C1: A background run of `epic verify` writes the fingerprint of the code it ran on into its result.
- [x] E12-T02-C2: `devflow status` says that the last run is for the code of now, or that it is for older code and the verify has to run again.
- [x] E12-T02-C3: A result for older code is never called a proof that is written and ready to commit.
Out of scope: the proof of the epic, the lock and the log of the run
Documents: docs/commands.md (`epic verify`), docs/plan/debts.md

## T03 cancel-order
status: completed | issue: github#227 | branch: feature/E12-T03-cancel-order | pr: #228 (fd28867) | depends: none
Goal: `epic cancel --approved` deletes nothing on the remote before the record of the cancellation is there.
- [x] E12-T03-C1: With a remote, `devflow epic cancel --approved` pushes the `docs/` branch to it before it deletes any branch on the remote.
- [x] E12-T03-C2: When that push fails, no branch is deleted here or on the remote, the reason is named, and the report says what to do by hand.
- [x] E12-T03-C3: Without a remote the branches are deleted here as before.
- [x] E12-T03-C4 [manual]: The developer saw `scripts/test-macos.sh` and `scripts/test-linux.sh` green on the final code of the epic.
Out of scope: merging the `docs/` branch (the developer's pull request)
Documents: docs/commands.md (`epic cancel`), docs/plan/debts.md
