# 0002: One program, with a copy in the project

Status: accepted (2026-12-21)

## Context

All layers of a project must run the same devflow version. A program file is built for one platform, so it does not belong in git.

## Decision

There is one executable, `devflow`; the hooks call it too (`devflow hook <event>`). Each project runs its own copy in `.devflow/bin/devflow`, ignored by git. The tracked file `.devflow/version` names the version. The installed `devflow` finds the project and hands over to the copy, or puts it in place when it is missing.

## Consequences

- After a fresh clone the copy and the git hooks are missing until the first `devflow` command runs.
- A git hook that finds no copy stops the step and names the command that restores it.
- Worktrees and frozen copies use the program of the main working copy, found through the common git directory.
- An upgrade changes one tracked line, `.devflow/version`, plus the hooks and texts that changed.
