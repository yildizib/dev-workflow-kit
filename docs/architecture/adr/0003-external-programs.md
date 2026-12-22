# 0003: Git and GitHub through their commands

Status: accepted (2026-12-21)

## Context

devflow needs git data and GitHub, and has no libraries for either.

## Decision

devflow starts `git` and `gh` as child processes, with an argument list and never through a shell. Only the check commands of the configuration run through `sh -c`, because the project writes them as shell lines. `git` is required; `gh` only when GitHub is connected.

## Consequences

- `gh` keeps the login; devflow never sees or stores a token.
- Ignore rules are answered by `git check-ignore`, not by our own code.
- Output is read in the machine formats (`-z`, `--porcelain`, `--json`).
- `devflow setup check` reports a missing program.
