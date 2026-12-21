---
id: T01
epic: E12
title: Hook and guard fixes
status: in_progress
issue: 40
branch: feature/40/hook-fixes
pr:
---
## Goal
Fix the weaknesses found in review of the hooks and the guard.

## Acceptance criteria
- E12-C1: Before the first commit (unborn HEAD) the branch name rule and the issue-number rule still apply in `pre-commit` and `commit-msg` (branch read with `git symbolic-ref --short -q HEAD`); the first commit on `main` stays allowed (E06-C9).
- E12-C2: The guard restores directory and branch when a subshell ends, so a `cd` inside `( ... )` does not leak.
- E12-C3: `pre-commit` never accepts an empty receipt: the tree must be non-empty and equal to the receipt, as in the guard.
- E12-C4: The staged secret scan wins over the history scan (`SECRETS_STAGED_CMD`, then `SECRETS_CMD`); pinned by a test, already documented in security.md.
- E12-C5: Backticks are data in single quotes and heredocs and run in double quotes; pinned by a test.

## Notes
- E12-C5 is a pinned behavior, not a change: a backtick inside double quotes runs in the shell, so the guard looking at it is correct. The earlier "false alarm" came from the guard asking about a push that had no proof, not from the backtick itself.
- The weak-receipt item was narrowed to the empty-receipt case: an empty receipt matched when `git write-tree` failed (conflicted index).
