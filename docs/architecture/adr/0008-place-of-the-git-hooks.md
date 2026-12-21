# 0008: The git hooks lie in the git folder

Status: accepted (2026-12-21)

## Context

git does not take hooks from a repository; every clone has to switch them on. They have to work in every working copy and on every branch, also on `gh-pages`, which holds no file of devflow. And a project can have hooks of its own.

Until now `init` wrote them into the tracked folder `.devflow/hooks/`. The setting `core.hooksPath` can point there, but on a branch without that folder git finds no hook and checks nothing, without a word. The setting also switches off every hook in `.git/hooks`.

## Decision

- devflow writes `pre-commit`, `commit-msg` and `pre-push` into `.git/hooks`, where git looks by default. All branches and worktrees share this folder. No setting of git is changed.
- Each of them calls one script, `.git/devflow/hook`, which checks the program copy (0002) and runs it. When the script or the copy is missing, the step stops.
- `init` writes the hooks after its own commit. In a clone the first devflow command writes them, and every later command puts back what is missing.
- A hook that is there already belongs to the project. devflow never changes it, and never writes through a link. `init` and `setup check` name it and show the lines with which it calls devflow. The same holds when `core.hooksPath` names another folder.
- The tracked folder `.devflow/hooks/` goes away: git would not use it, and two copies of a hook could differ.

## Consequences

- A pull or another branch cannot change what a hook does; only devflow itself does.
- A project can be moved to another folder, because the hooks look for the git folder each time.
- Between a clone and the first devflow command nothing is checked. No tool can change that: git forbids it.
- While a hook of the project does not call devflow, that step is not checked. `setup check` shows it but does not fail, because a hook manager can call devflow in a way that devflow does not see.
- Whoever gives an install up deletes the three hooks in `.git/hooks`.
