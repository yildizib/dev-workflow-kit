# E25 release-path

Status: accepted (2026-12-28)

Issue: github#380

Goal: A release, a release fix and a hotfix run from start to end with the steps that devflow names.

Out of scope: raising the version (E26); a real run against GitHub, which comes with the release itself

## Epic criteria

- After a release made by devflow, a hotfix and a release fix are approved, shipped and finished with the steps that devflow names, without a git command by hand.
- The agent can cut a release; the secret scanner still reads what is committed.
- The full QA, the build of the packages and the check of the way back run with the packages that the code of the release names, and not with those of the working copy.
- The packages that the developer saw at `release ship` are the ones that are published.
- What is typed before a question of a decision appears does not answer it.

## Decisions

- The base of a branch is one rule in the core: `develop` for an epic, `main` for a hotfix, `release/<version>` for a release fix. The approval and the review use it.
- A commit whose text devflow writes itself needs no reading by the agent. The scanner still runs, and an agent cannot set the mark of such a commit (E24).
- The copies move out of the project folder, because Node and other tools look for installed packages in the folders above. They then find nothing by accident, so every copy that runs commands of the project needs `setup:`, also where the packages are built and where `release finish` and `fix finish` try the merge.
- `setup:` runs every time in the copies of a release, and in the copy of `epic verify` when its content changed. The copy of the commit hook keeps its rule of today, because a commit must stay fast.
- The workflow of the host is started by `release ship` only. A tag that is pushed builds nothing.
- A release fix gets one task with the list of the failures: several failures often have one cause. The agent splits it when they do not.
- `unsafe` is forbidden and there are no crates, so the way to throw away typed input is settled in the first step of T07.

## Change log

- 2026-12-29: T09: The epic review found that a run of the host that still builds could replace the packages built here
- 2026-12-29: T10: The run of the checks on Linux found tests without a name for commits, and a half-written file of a killed run that stops every later epic verify
