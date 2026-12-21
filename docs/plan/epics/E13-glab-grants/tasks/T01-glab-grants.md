---
id: T01
epic: E13
title: glab grants and proofs
status: completed
issue: 41
branch: feature/41/glab-grants
pr: 43
---
## Goal
Let the grants issue-open, pr-open, issue-edit and pr-edit work for `glab` with the same proofs as for `gh`.

## Acceptance criteria
- E13-C1: An issue or MR that `glab issue create` or `glab mr create` printed in this session is recorded as proof, per session.
- E13-C2: With the grant and the proof, the `glab` step is not asked: create (issue text with acceptance criteria; MR into develop from a clean, pushed tree with a quick receipt) and update or note of an issue or MR opened in this session.
- E13-C3: Without the grant or without the proof, the step is still asked; merge and close with `glab` are always asked.
- E13-C4: The protected branches (`main`, `develop`, `gh-pages`) stay protected for `glab`: an MR into another branch is asked, and deleting one with `glab api` is blocked.
- E13-C5: The docs and the drift test name the same `glab` rules as the grants.

## Notes
- `glab mr merge`, `glab mr close` and `glab issue close` have no grant: their proofs would need GitLab output that this kit has never tried.
