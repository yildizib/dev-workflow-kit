# E08 epic-close

Status: accepted (2026-12-22)

Issue: pending

Goal: An epic is reviewed, tested, accepted and merged into `develop`, by pull request or locally.

Out of scope: releases

## Epic criteria

- An epic does not close while a task is open, the epic review is missing or out of date for the code, or the proof of the epic does not match the code; each of them stops the close and is named.
- `devflow epic verify` runs the medium QA on a frozen copy of the epic branch and writes `proofs/epic.md` with the result of every criterion and a demo part a person can follow.
- Only the developer accepts the epic, and the acceptance holds for the code that was verified: a change of code afterwards asks for review, verify and acceptance again.
- `devflow epic close` takes the current `develop` in, sets the epic to `completed` as the last commit, merges it into `develop` with a merge commit (by pull request with GitHub, locally without) and cleans up.
- `devflow epic cancel` shows what exists and cancels an epic only with the developer's approval, without losing merged work.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The proofs follow the rules of the tasks.** `proofs/epic.md` is written only by the script and records the fingerprint of the code it ran on; a change under `docs/`, in `AGENTS.md` or in `CLAUDE.md` does not invalidate it (product document, section 10).
- **The review is a recorded step, like the review of a task.** A finding becomes a task of the epic or a debt in `docs/plan/debts.md`; a new task sends the epic back to the task loop.
- **The close is by pull request with GitHub and local without**, the same as the merge of a task (E06): a merge commit in both, so the epic can be reverted as one unit.
- **Closing, accepting and cancelling are the developer's steps; the agent prepares them** and the hook asks for them whatever is granted (E07).

## Change log
