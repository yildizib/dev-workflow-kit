---
id: T01
epic: E10
title: Scope option for migrate
status: in_progress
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
- Not implemented: merging an existing `.claude/settings.json`. As with `--scope all`, an existing file is never overwritten and an ATTENTION line asks the user to merge by hand. A real JSON merge would be a separate task.
- With `--scope kit` the skill is not written into the project (it is installed per user by `docs/install-skill.sh`), and `.gitattributes`, `AGENTS.md` and `CLAUDE.md` are not written either; an ATTENTION line says the rules are not loaded.
- The user approved the plan on 2026-12-21. The epic number is E10 because E09 was not used for a plan.
