# E03 git-hooks

Issue: github#117

Goal: A bad commit or push is stopped: failed checks, a secret, a missing ID, a permanent branch.

Out of scope: the hooks of the agent (E07), looking up a proof before a push (E05), the plan check of a `docs/` branch (E04).

## Epic criteria

- In a project that `devflow init` has just set up, a commit with a failed check, a secret or a wrong ID, and a commit or push to a permanent branch, are each stopped with a message that says what to do.
- The hooks are switched on in this repository, and its own commits go through them.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The hooks are switched on last (T07, T08).** Until then a hook that cannot check would block every commit.
- **Until E07 the tag of an agent's commit is checked for its form only.** The hook that writes the name of the model comes with E07; refusing an unknown model before that would block every commit of the agent.
- **`gh-pages` changes only by a merged pull request from a `pages/<topic>` branch**, decided by the developer. A direct commit or push is stopped. The merge on GitHub runs no local hook, and fetching its result makes no commit, so neither is stopped.
- **Released false alarms are a file of the project**, `.devflow/allowed-secrets`, so they hold on every branch and machine. That the agent does not write this file itself is guarded by its rights (E07); until then the pull request shows it.

## Change log

- 2026-12-21: T09 added, for two findings of the epic review: a push stopped with an error of git while a merge had a conflict, and a pushed tag was not scanned.
- 2026-12-21: first draft, approved by the developer.
