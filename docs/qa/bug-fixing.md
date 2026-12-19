# Bug fixing guideline

A bug fix is not done without a test that would have caught that bug beforehand. Goal: to know by test, not by memory, that the bug has not come back.

## Steps

1. **Open an issue.** A bug is also an issue ([issue writing](../workflow/issue-writing.md)). Goal: the expected behavior. Acceptance criterion: the case where the bug can no longer be reproduced (`E01-C7: Login with an empty password is rejected`). Out of scope: searching for the same bug in other modules (that becomes a new issue).
2. **Open a branch:** `feature/<issue-no>/bug-<short-description>`. For an urgent bug in production use `hotfix/<issue-no>/...` ([git workflow](../workflow/git-workflow.md)).
3. **Write a red test first.** The smallest test that reproduces the bug. Put the criterion ID in the test name (`test_E01_C7_empty_password_rejected`). **Run the test and see that it is red.** A test that is not red does not catch the bug.
4. **Fix.** The smallest change that removes the bug. Side cleanups and refactoring are separate issues.
5. **Turn the test green** and run the quick layer as on every change ([general QA standard](general-qa-standard.md)). Reassess affected places: does the same root cause exist elsewhere? If so, open a new issue; do not fix it in this work.
6. **In PR self-review** verify the test really catches the bug: if the fix is reverted, the test must be red.
7. **Root cause.** If there is a lesson from the bug (a missing test class, a wrong assumption), write one sentence in the PR description. If an architectural decision changed, write an ADR ([decision records](../architecture/decision-records.md)).

## Bugs found at the epic gate

If full QA comes out red, each finding becomes a new sub-task within the epic (with its own issue and acceptance criterion). After the fixes are done, full QA runs again (`full_qa.sh --freeze` creates a new `-rc2` tag) and the evidence is regenerated.

## If the test fits the quick layer, put it there

If the test that catches the bug takes seconds, it goes in the quick layer; if it is slow or depends on the real world, it goes to the epic gate ([classification by cost](general-qa-standard.md)). In the trial project, most bugs caught at the epic gate could have been caught by cheap tests in the quick layer.

## Instructions for Claude

- Do not start a bug fix without writing a test; show the red test first, then fix.
- Do not say "fixed" without seeing the test red.
- Do not make changes outside the fix; propose what you find as new issues (ask for user approval to open them).
