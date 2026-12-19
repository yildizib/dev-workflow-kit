---
id: T01
epic: E01
title: Block commits whose content has not passed the quick layer
status: completed
issue: 5
branch: feature/5/test-receipt
pr: 6
---
## Goal
`pre-commit` accepts a commit only if `scripts/quick.sh` was green on exactly the content being committed, so "I ran the tests" rests on evidence instead of a claim.

## Acceptance criteria
- E01-C1: When `quick.sh` is green and the working tree has no unstaged changes or untracked files, it saves the fingerprint of the staged content (`git write-tree`) as a receipt in the git directory.
- E01-C2: When `quick.sh` is red or not configured, it saves no receipt.
- E01-C3: When there are unstaged changes or untracked files that are not ignored, `quick.sh` still runs the checks but saves no receipt and says why.
- E01-C4: `pre-commit` lets the commit through when the receipt matches the staged content, without running any test itself.
- E01-C5: `pre-commit` blocks the commit when the receipt is missing or differs, and the message names `scripts/quick.sh`.
- E01-C6: A commit that changes only `.md` files needs no receipt.
- E01-C7: When `QUICK_TEST_CMD` is empty in `scripts/qa.conf`, `pre-commit` does not ask for a receipt, so projects that are not set up yet are not locked out.
- E01-C8: Each worktree has its own receipt; a receipt from one does not unlock a commit in another.

## Out of scope
- Matching tests to acceptance criterion IDs (why: separate step, see the epic)
- Judging test quality or coverage (why: the receipt proves that tests ran, not that they are good)
- Preventing `git commit --no-verify` outside Claude Code (why: git itself allows it; only CI can close that gap)

## Notes
- The receipt path comes from `git rev-parse --git-path`, which is per worktree; it never enters the repo.
- New daily order: `git add`, `scripts/quick.sh`, `git commit`. The QA and git workflow docs must say so.
- Committing only part of the changes requires setting the rest aside first. If this is too strict in practice, moving the check to `pre-push` is the fallback.
- Decided: while a rebase, merge, cherry-pick or revert is in progress (`rebase-merge`, `rebase-apply`, `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD` in the git directory) `pre-commit` asks for no receipt, because the replayed content was checked when it was first committed. A plain detached HEAD is treated like any branch.
