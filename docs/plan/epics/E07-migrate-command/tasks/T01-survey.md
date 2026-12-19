---
id: T01
epic: E07
title: Survey a project under way
status: completed
issue: 21
branch: feature/21/migrate-survey
pr: 26
---
## Goal
`devflow.sh migrate` looks at a project under way and reports what it found and what is in the way, without changing anything.

## Acceptance criteria
- E07-C1: `devflow.sh migrate --project <dir>` without `--apply` changes no file in the project and no git setting.
- E07-C2: It lists existing plan files (`PLAN.md`, `TODO.md`, `ROADMAP.md`, a `docs/plan/` that is not in the kit's format) and the files `init` would leave alone.
- E07-C3: It lists the obstacles first: local branches whose names break `feature/<issue-no>/<description>` (marking those with an open PR), a missing `develop`, and uncommitted changes.
- E07-C4: Without `gh` or network it still works and says what it could not check.
- E07-C5: `init` in a project that has a plan moves nothing and points to `migrate`.

## Out of scope
- Writing any file (why: T02 and T03)
- Reading issue contents (why: the assistant does that in T03)
