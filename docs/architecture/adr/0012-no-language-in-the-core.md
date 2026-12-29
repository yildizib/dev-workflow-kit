# 0012 No language in the core

Status: accepted (2026-12-29)

## Context

devflow read the output of `cargo test`, JUnit XML and LCOV, and it decided some commands of cargo by rules of its own. The field test of 0.3.0 with a Node project showed what that costs: a project in another language had to bring one of these formats, and its commands were asked where those of Rust were not.

## Options

- **A reader for each format and an adapter for each language.** Comfortable for the languages that have one, but devflow would grow with every tool and still leave out the next.
- **One plain form that every command can write.** A project needs a short script when its tool prints something else.

## Decision

- The program names no language, no tool of a language and no report format, Rust included. An architecture test checks it.
- The commands of the tests write one line for each test: `passed <test>`, `failed <test>` or `skipped <test>`.
- The command of `coverage` gets the threshold and the changed files, and its exit code decides. devflow reads no coverage number.
- The commands of the checks and the entries of `run:` are not asked; every other program that devflow does not know is, in every language.

## Consequences

- `results:` in a configuration is refused with its line and with what takes its place.
- A project wraps a tool that prints another format. This repository does it with `scripts/test-lines.sh` and `scripts/coverage.sh`.
- The part of `.gitignore` that devflow writes no longer names the folders of a language, such as `node_modules/`. A project that relied on it names them in its own part.
