# E13 fix

Status: accepted (2026-12-23)

Issue: github#280

Goal: A hotfix reaches `main`, and a failure of the full QA is fixed on the release branch, each by a fix epic.

Out of scope: publishing pages

## Epic criteria

- A hotfix reaches `main` and comes back into `develop`, and a failure of the full QA is fixed on the release branch, each by a fix epic that `devflow fix` commands open, verify, ship and finish.
- A fix epic is open beside the open epic, one at a time, and it keeps the rules of every epic: the task-level checks, the review, the proof and the decision of the developer at the ship step.
- Nothing of a fix is written by hand: its frame, its notes, its tag and its proofs come from commands.

## Decisions

- A fix epic has one branch, `hotfix/E<ID>-<topic>`, and no task branches: the work is committed on that branch with the epic ID in the message (product document 6.11).
- `fix start` takes the next free epic ID from the plan on `develop`. A hotfix is cut from `main` and goes into a release of its own, the next patch version after the last tag; a release fix is cut from `release/<version>` and goes into the release it fixes. The epic is added to `plan.md` on the fix branch.
- A release fix collects the failures of one full QA run (the proof that `release verify` wrote) into one task each, with one pull request into the release branch.
- `fix ship` and `fix finish` use what `release ship` and `release finish` already do: the full QA must be green for this code, the pull requests are made by `gh`, and the packages are built from the tag.
- A fix epic has no medium QA and no acceptance: the full QA covers the first, and the developer's decision to ship is the second.
- Publishing pages is not part of this epic.

## Change log
