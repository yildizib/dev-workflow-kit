---
id: T01
epic: E10
title: Scope option for migrate
status: created
issue: 36
branch: feature/36/migrate-scope
pr:
---
## Goal
Let the user bring only the kit into a project that is already under way, without a survey or conversion of its plan and issues.

## Acceptance criteria
- E10-C1: Without `--scope`, migrate behaves as before (`all`).
- E10-C2: `--scope kit` writes only `.devflow/`, `.claude/settings.json` and the skill files; `docs/plan/` and `AGENTS.md` stay unchanged.
- E10-C3: `--scope kit` neither asks about nor converts the project's plan or issues.
- E10-C4: An invalid scope value stops with a clear error and writes nothing.
- E10-C5: The dry run lists the files that the chosen scope would write; `--apply` writes them only after the user's approval.
- E10-C6: The skill and README describe `--scope`.

## Notes
- Open decision: with `--scope kit`, an existing `.claude/settings.json` of the project is merged, never overwritten, so the project's own rules stay.
- The user approved the plan on 2026-12-21. The epic number is E10 because E09 was not used for a plan.
