---
id: T01
epic: E05
title: Move the kit into .devflow/ and leave docs/ to the project
status: completed
issue: 14
branch: feature/14/kit-in-devflow-folder
pr: 15
---
## Goal
Keep the kit apart from what a project writes: the kit lives in `.devflow/`, the project owns `docs/`.

## Acceptance criteria
- E05-C1: Every kit file that the project does not write lives under `.devflow/` (scripts, hooks, guidelines, templates); `docs/` holds only what the project produces. Files that tools look for in the root stay there. `.devflow/` is committed.
- E05-C2: `.devflow/qa.conf` holds the project's commands; init creates it and update never overwrites it.
- E05-C3: `/devflow update` moves both older layouts (root folders up to 0.4.0, `docs/` in 0.5.0): files the project changed are kept, the project's other files in those folders stay, nothing at the new place is overwritten, granted permissions, guards and git hooks keep working, and the dry run changes nothing.
- E05-C4: The guard asks before merging a PR that changes anything under `.devflow/`, also when `pr-merge` is granted.
- E05-C5: Scripts under `.devflow/` count as code: they need a quick-layer receipt and a change to them makes epic evidence stale. Only `version`, `manifest.tsv` and documentation are exempt from the receipt.
- E05-C6: Init, and an update that moves an older layout, mark `.devflow/` as generated in the project's `.gitattributes` without changing its other lines.

## Out of scope
- Ignoring `.devflow/` in git (why: worktrees, clones and CI would have no hooks, guard or QA scripts)
- A local-only mode that hides the kit from the repository (why: not needed now)
- CI (why: separate issue)

## Notes
- `.devflow/` is committed, and `qa.conf` lives in it: both decided by the user.
- `docs/skills`, `docs/tests` and `docs/install-skill.sh` exist only in the kit repository and stay there.
- 0.5.0 was not released; projects move straight to 0.6.0.
