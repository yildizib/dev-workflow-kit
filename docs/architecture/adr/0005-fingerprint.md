# 0005: Fingerprint from git objects

Status: accepted (2026-12-21)

## Context

Proof is bound to the exact code it ran on.

## Decision

The fingerprint is the git hash of the sorted list of path, mode and blob of every tracked file in the commit, without `docs/`, `AGENTS.md` and `CLAUDE.md` (`git ls-tree`, then `git hash-object --stdin`). `verify` refuses a working tree with uncommitted changes to files that count.

## Consequences

- No hash code of our own.
- The same code gives the same fingerprint on every branch and machine.
- Work has to be committed before it is verified.
