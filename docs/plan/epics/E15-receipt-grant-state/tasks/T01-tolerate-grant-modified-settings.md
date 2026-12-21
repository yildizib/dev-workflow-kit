---
id: T01
epic: E15
title: tolerate the grant-modified settings.json in the receipt rule
status: completed
issue: 58
branch: feature/58/receipt-grant-state
pr: 59
---
## Goal
quick.sh saves the receipt when the unstaged changes are only the local grant state of `.claude/settings.json`.

## Acceptance criteria
- E15-C1: An unstaged `.claude/settings.json` that is not staged does not stop the receipt.
- E15-C2: Any other unstaged change, an untracked file, or a staged settings.json with further unstaged edits still stops the receipt.
