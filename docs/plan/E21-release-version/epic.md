# E21 release-version

Status: accepted (2026-12-23)

Issue: github#321

Goal: A release or a hotfix cannot go on when the version that the project reports is not the version number of the release.

Out of scope: writing the version into a file for the project (6.10 stays: devflow writes it into no file)

## Epic criteria

- The configuration of a project can name the command that prints the version of the project, and devflow takes that version from the command, not from any file it knows by name.
- `release check`, `release start`, `release verify` and `release ship` stop when the version that the project reports is not the version number of the release, and say both numbers.
- `fix verify` and `fix ship` stop on the same difference for a hotfix, and `fix start` does not check it, because the fix epic raises the version itself.
- A project that names no such command is not stopped, and each of these commands says that the version was not checked and which setting would check it.
- This repository reports 0.3.0 in `Cargo.toml`, `Cargo.lock` and `.devflow/version`, and the program of the git hooks is the one of that version.

## Decisions

- The setting is one key of `.devflow/config.yml`, `version: <command>`, a single command like `setup`. The core knows no build tool: for devflow the command reads `Cargo.toml`. devflow still writes the version into no file (product document 6.10).
- A release is checked where its version is already raised, so the command runs in a clean copy of the commit that is meant: of `develop` for `check` and `start`, of the release branch for `verify` and `ship`, of the fix branch for a hotfix. The working copy cannot make a difference.
- A hotfix raises its version inside its fix epic, so it is checked at `fix verify` and `fix ship`; at `fix start` `main` still reports the old number, and a check there would refuse every hotfix.
- A project without the setting is not stopped, because a project may have no version of its own. The commands say plainly that nothing was checked. This is not a way around the check for a project that has the setting: the file is part of the fingerprint, so the developer decides a removal.
- The task that raises the version of this repository comes after the check, so the check is first proven on the number that it protects.

## Change log
