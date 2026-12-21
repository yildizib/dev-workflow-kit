---
id: T02
epic: E17
title: close the false greens of the quick layer and the evidence
status: completed
issue: 69
branch: feature/69/false-greens
pr: 72
---
## Goal
A change cannot be green while the tests that check it did not run, and only a test's name links it to a criterion.

## Acceptance criteria
- E17-C3: A staged deletion next to other changes is in `CHANGED_FILES`, so its tests are selected; the linter lists still hold existing files only.
- E17-C4: For a changed `.md` file the quick layer also selects every test class that names this file.
- E17-C5: A criterion ID that appears only in a test's output does not link the test to the criterion.

## Out of scope
- The mapping of files other than `.md` (why: no gap was found there)
