# E04 plan

Issue: github#137

Goal: The plan and the documents are created and checked by commands.

Out of scope: starting an epic and changing the tasks of an open one (E05), the lock of the criteria (E07), checking what a document says.

## Epic criteria

- In a new project the way from `devflow product start` to an accepted plan can be walked with the commands alone, and every step says what comes next.
- `devflow plan check` and `devflow epic check` are green in this repository, and each kind of mistake named in the tasks is found with file and line.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The checks come first (T01 to T04), the commands that write come after.** This repository has a plan already, so the checks are of use from the first task on.
- **A command writes the frame, the agent writes the content.** `start` and `new` never overwrite a file that exists.
- **The developer approves in the conversation; the agent records it with `--approved`.** A document carries `Status: draft` or `Status: accepted (<date>)`. devflow cannot see who said yes, so the record shows up in the pull request into `develop`. The rights of the agent come with E07.
- **A document that is not written yet is not a mistake.** A check names what it looked at, so a missing document is never shown as passed.

## Change log

- 2026-12-21: T09 added, for two findings of the epic review: `brainstorm close` did not say what comes next, and an approved plan could be deleted without `plan check` noticing.
- 2026-12-21: first draft, approved by the developer.
