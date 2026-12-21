---
id: T01
epic: E16
title: freeze tolerates the grant-modified settings.json
status: completed
issue: 61
branch: feature/61/freeze-grant-state
pr: 62
---
## Goal
`--freeze` ignores an unstaged change of `.claude/settings.json` only.

## Acceptance criteria
- E16-C1: With only an unstaged `.claude/settings.json` change, `--freeze` tags and starts full QA.
- E16-C2: Any other uncommitted change, a staged settings.json, or an untracked file still makes `--freeze` refuse.
