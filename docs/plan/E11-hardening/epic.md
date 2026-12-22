# E11 hardening

Status: accepted (2026-12-22)

Issue: github#210

Goal: The GitHub write commands are proven against a real GitHub, the debts of E08 are paid, and the commands are tested on macOS and Linux.

Out of scope: releases, new commands

## Epic criteria

- The `gh` write commands that `task finish`, `epic close` and `epic cancel` use ran once against a real GitHub, in a throwaway private repository, and what they did is recorded.
- `devflow epic cancel --approved` leaves nothing to do by hand: the plan folder reaches `develop` through a `docs/` branch and the branches nobody needs are deleted.
- `devflow epic verify` runs the medium QA in the background, as the product document says.
- Every check command and the functional tests ran on the final code on macOS, in an isolated tmux session, and on Linux, in Docker.
- The three debts of E08 are paid and removed from `docs/plan/debts.md`.
- This project has `trackers: github`, and this epic closes by a pull request that devflow opens.

## Decisions

- **The real GitHub is tried in a throwaway private repository, not in this one.** A wrong write command then leaves no pull request or issue behind in the project; only after it is green is `trackers: github` switched on here (T05).
- **`trackers: github` waits for T05.** The line is kept in a git stash until then, so that this epic does not use commands that were never tried.
- **No new command.** The background run of `epic verify` is read with `devflow status`.
- **The platforms are macOS and Linux.** The compiled packages of the release 0.1.0 are decided with that release, not here.

## Change log

- 2026-12-22: T06: the first epic verify showed that the mark of its background run reaches the tests, which then fail; T06 corrects it
