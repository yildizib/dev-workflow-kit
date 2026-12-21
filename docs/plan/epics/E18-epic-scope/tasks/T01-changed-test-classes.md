---
id: T01
epic: E18
title: select only the changed test classes
status: completed
issue: 75
branch: feature/75/changed-test-classes
pr: 80
---
## Goal
A sub-task that adds or changes a test in the shared test file does not run every test.

## Acceptance criteria
- E18-C1: When only the inside of test classes changed in `docs/tests/test_scripts.py`, the quick layer selects those classes and the classes that the other staged files select.
- E18-C2: A change outside the test classes (imports, helpers, the base class) or a removed class runs the whole suite.

## Out of scope
- Other test files and other languages (why: `quick_select.py` belongs to the kit repository, not to projects)
