# E09 release

Status: accepted (2026-12-22)

Issue: github#262

Goal: A release reaches `main` after the full QA, with its notes and its compiled packages, by commands.

Out of scope: hotfix and release fix (E13), publishing pages

## Epic criteria

- A release is cut, checked, verified and shipped to `main` by `devflow release` commands, and the developer decides at the ship step only.
- The release notes come from the closed epics, and the packages come from the tag in a clean copy, with their checksums.
- Nothing of a release is written by hand: the notes, the tag and the proofs come from commands.

## Decisions

- devflow does not write the version into the files of the project: the project owns its version file. The version is the argument of `release start` and must be higher than the last tag.
- The packages are for macOS on Apple Silicon and Linux x64, described under `package:` in `.devflow/config.yml`; compiled files are never committed.
- Hotfix and release fix are E13; publishing pages is not part of this epic.

## Change log

- 2026-12-22: T01: the must-have points are free text and cannot be matched to epics by a program; the developer approved on 2026-12-22 that release check lists the epics that are not completed and prints the must-have list
- 2026-12-23: T08: The developer approved a new task T08: ship builds the packages before any outward step, so a failed build leaves no tag without a release.
