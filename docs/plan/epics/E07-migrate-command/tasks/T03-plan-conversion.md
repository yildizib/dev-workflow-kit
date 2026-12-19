---
id: T03
epic: E07
title: Convert the old plan with approval
status: completed
issue: 23
branch: feature/23/migrate-plan-conversion
pr: 28
---
## Goal
The skill converts an existing plan into the kit's format, proposes first and writes only after the user approved.

## Acceptance criteria
- E07-C11: SKILL.md has a `/devflow migrate` section: survey, then a table proposal (old entry, state, new place, issue number), unclear entries asked in one round, files written only after approval.
- E07-C12: Finished work does not become an epic; the old plan or a short summary stays as a record.
- E07-C13: Work in progress becomes an epic with sub-tasks and criterion IDs, keeps its issue numbers, and tests that already prove a criterion get the ID in their name; a criterion without a test stays without evidence, never GREEN.
- E07-C14: Work not started is planned in the same format, its issue is opened when its turn comes (with approval); ideas go to `docs/brainstorm/`.
- E07-C15: Old plan files are never deleted or overwritten without approval; the note at their top saying the plan is now under `docs/plan/` is added only with approval.
- E07-C16: A branch with a wrong name and no PR is renamed with approval; one with an open PR is merged or closed first; the hooks are installed after that.
- E07-C17: The section ends with `verify.py audit --remote` and shows what is left.

## Out of scope
- A script that converts free text (why: a script cannot judge what a plan means)
