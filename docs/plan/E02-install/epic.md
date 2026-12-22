# E02 install

Issue: github#98

Goal: `devflow init` sets up a new or existing repository; `devflow setup check` says what is missing.

Out of scope: `update`, `migrate`, the git hooks doing their checks (E03), the hooks and settings of the agent (E07), fetching another version (E10).

## Epic criteria

- In an empty folder and in a repository with code, `devflow init` followed by `devflow setup check` says exactly what the developer still has to fill in.
- `devflow setup check` is green in this repository.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The hook files are written but not switched on.** They call `devflow hook <event>`, which comes with E03. A hook that cannot check has to stop the step, so switching them on now would block every commit. E03 switches them on; until then `setup check` says that they are off.
- **This repository gets its kit in a task of its own (T07).** It already has a plan, so `init` refuses it and points to `migrate all`, which comes with E10. The task writes the same files that `init` writes.
- **`init` commits only what it wrote.** Files of the developer that are not committed yet stay as they are. In a repository with commits it starts only from a clean working copy.
- **`main` and `develop` of a new repository start at the same first commit; `gh-pages` is empty.** It holds only published pages, so it gets a history of its own that starts with an empty commit, also in a repository that has code. The kit is not on it, so E03 has to make the hooks work there as well. `init` never pushes; it names the push the developer does once.
- **While devflow itself is developed, `DEVFLOW_HANDOVER=off` runs the program that was called.** Otherwise a freshly built program would hand over to the older copy in `.devflow/bin/`.
- **`setup check` does not demand a secret scan command.** The scanner is part of devflow and comes with E03. The `setup` command of a project is optional: a project without dependencies has nothing to install.

## Change log

- 2026-12-21: first draft, approved by the developer.
- 2026-12-21: `gh-pages` no longer starts at the first commit of the code, decided by the developer. T05 changes it for new repositories (T04) too.
- 2026-12-21: T08 added, approved by the developer. The epic review found that a repository can bring a program of its own as the copy, and that devflow runs it.
