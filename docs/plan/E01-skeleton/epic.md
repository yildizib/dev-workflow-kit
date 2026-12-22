# E01 skeleton

Issue: github#85

Goal: `devflow status` reads the plan and shows the releases and epics; the check commands of this project run.

Out of scope: every other command.

## Epic criteria

- One flow runs end to end: the built program, started in a real repository, shows its plan.
- There is at least one unit test and one functional test.
- Every check command ran once more on the final code of the epic.

## Decisions

- The flow is followed by hand, because devflow cannot run it yet. No proof file is written by hand: the pull request of a task carries the output of the checks instead.
- `devflow setup check` belongs to E02. Until then E01-T02-C2 and the last epic criterion stand in for the gate of the skeleton (product document, 6.4).
- The check commands come second, so that every later task is written under them.
- `AGENTS.md` starts with E01-T01, not with the plan, because the way to build the project is known only then.
- The spike comes early, because its answer can change E03 and E07.

## Change log

- 2026-12-21: first draft.
