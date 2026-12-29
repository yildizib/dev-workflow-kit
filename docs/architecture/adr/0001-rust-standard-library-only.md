# 0001: Rust with the standard library only

Status: accepted (2026-12-21)

## Context

devflow runs in every git hook and before every agent command. It has to start at once, install as one file and bring no supply chain with it.

## Decision

devflow is written in Rust (edition 2024). `Cargo.toml` has no dependencies, no build dependencies and no dev dependencies. It runs on macOS and Linux. Windows is not supported.

## Consequences

- We write and test our own small readers for JSON, JUnit XML, LCOV, the configuration and the plan files. (JUnit XML and LCOV are gone since 0012.)
- Secret patterns are matched by hand-written code (prefix, character set, length, entropy), not by regular expressions.
- The standard library has no HTTPS; see 0003.
- Tools used only while developing (rustfmt, clippy, a coverage tool) are not dependencies of the program.
