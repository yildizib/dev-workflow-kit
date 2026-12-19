---
title: /devflow migrate for projects that are already under way
status: open           # open | planned | dropped
epics:                 # filled when planned, e.g. E05, E06
---
## Question
`/devflow init` fits a new project. A project that is already under way has a plan, issues, branches and half-finished work. How does it get into the kit's plan without losing or inventing anything?

## What we know
- `init` never overwrites a file, but it does not look at an existing plan either: the project ends up with two plans.
- The git hooks reject commits on branches whose name breaks the rule, so open branches are stuck as soon as the hooks are installed.
- `develop` is required; many existing projects only have `main`.
- An epic closes only with evidence from a test run. Work finished before the kit has none.

Agreed with the user (2026-12-20):
- `init` is for new projects, `migrate` for projects under way.
- An existing plan is converted only after the user approved the proposal.
- Finished work does not become an epic; it stays as a record.
- Work in progress becomes epics and sub-tasks and keeps its issue numbers.
- Work not started is planned the same way; ideas go to `docs/brainstorm/`.
- Old plan files are never deleted or overwritten without approval.
- Branch names that break the rule and a missing `develop` are reported first.
- Failing tests come first; the README gets one line in each language.

## Ideas
- Option A: only instructions in the skill. Quick to write, but nothing testable and every run differs.
- Option B: a script does everything. Testable, but a script cannot judge what a free-form plan means.
- Option C (proposed): a read-only script collects the facts (plan files, issues, branches, `develop`), the assistant proposes the mapping as a table, and writes the files after approval. `verify.py audit` checks the result.

## Decisions (user, 2026-12-20)
- [x] `migrate` does everything, skeleton included. `init` that finds an existing plan moves nothing and points to `migrate`.
- [x] Sources: plan files in the repository and open issues and PRs, matched with each other. What exists on one side only is asked.
- [x] Old plan files stay where they are and get a line at the top that the plan is now under `docs/plan/` (with approval).
- [x] Open branches with a wrong name: without a PR they are renamed to `feature/<issue-no>/...` (with approval); with an open PR they are merged or closed first, because renaming breaks the PR. The hooks are installed after that.

## Sketch
Option C. One epic, planned as E07 with its own issue, on its own branch after #17 is merged:
- T01 Survey: `devflow.sh migrate` without `--apply` changes nothing and reports plan files, open issues and PRs, branch names, a missing `develop` and uncommitted changes, the obstacles first. `init` points to it when it finds a plan.
- T02 Skeleton: `devflow.sh migrate --apply` adds the skeleton like `init`, but installs the hooks only when no open branch breaks the rule.
- T03 Conversion: the skill section `/devflow migrate`. The assistant shows a table (old entry, state, new place, issue number), asks about unclear entries in one round, and writes epics, sub-tasks and drafts on a feature branch after approval. Finished work stays a record, issue numbers stay, criteria without a test stay without evidence. Criteria of work in progress get IDs, and the tests that already prove them get the ID in their name. Work not started gets its issue when its turn comes (with approval).
- T04 README, one line in each language, and the check with `verify.py audit --remote` at the end.

Each sub-task starts with failing tests.

## Outcome
Not planned yet: the epic and its issue follow when the user agrees with this sketch.
