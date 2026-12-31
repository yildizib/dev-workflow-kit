# E31 raise-version

Status: accepted (2026-12-31)

Issue: github#457

Goal: `release start` raises the version of this project, so that a release needs no epic only for its number.

Out of scope: the notes (E30); any other change of the release path

## Epic criteria

- E31-C1: The command of `raise_version:` in the configuration of this project, run with a number on a copy of the project, makes `Cargo.toml`, `Cargo.lock` and `.devflow/version` carry that number, and the command of `version:` then prints it.
- E31-C2 [manual]: `release start 0.3.1` raises the version of this project by itself, in one commit on the release branch, and the project then reports 0.3.1.

## Decisions

- The command is a script of this repository, `scripts/raise-version.sh`, because the three files need three different edits and `sed -i` differs between macOS and Linux.
- The setting `raise_version:` is the developer's: the developer approves its first line.
- The goal is the number 0.3.1 by this command, not by hand, so that no later release needs an epic for its number.

## Change log
