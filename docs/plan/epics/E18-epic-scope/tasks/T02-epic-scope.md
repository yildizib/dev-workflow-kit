---
id: T02
epic: E18
title: give the epic gate the scope of its epic
status: completed
issue: 76
branch: feature/76/epic-scope
pr: 81
---
## Goal
The full QA of an epic knows which files the epic changed, so its commands can limit themselves to them.

## Acceptance criteria
- E18-C3: For an epic label, `full_qa.sh` gives its commands the files changed by the commits that name an issue of this epic, in the same variables as `quick.sh`; commits of other epics do not count.
- E18-C4: For a release or any other label, and when no commit of the epic is found, the commands are told to check everything.
- E18-C5: The selection always contains the tests that carry a criterion ID of the epic, so that no criterion stays EMPTY because its test was not selected.
- E18-C6: The report names the scope (the epic's files, or everything) and the number of files.

## Out of scope
- Forcing a project to use the scope (why: a command that ignores the variables keeps checking everything)

## Notes
The attribution of commits to epics exists already in `verify.py` (`late_changes`). The test of E14-C4 states the old rule and is replaced here.
