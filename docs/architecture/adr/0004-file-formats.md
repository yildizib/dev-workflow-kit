# 0004: File formats

Status: accepted (2026-12-21)

## Context

The configuration, the test results and the coverage report need formats we can read without a library.

## Decision

- Configuration: `.devflow/config.yml` in a small subset of YAML: keys, one level of nesting, plain values and lists. Anything else is an error with its line number.
- Test results: JUnit XML, or the text output of `cargo test`. (Replaced by 0012.)
- Coverage: LCOV. (Replaced by 0012.)
- Plan files: the Markdown patterns of the product document, section 11. A line devflow does not understand is an error with file and line, never skipped silently.

## Consequences

- A YAML feature outside the subset is refused, never guessed.
- A project whose tools write another format converts it in its own check command.
- When devflow writes a plan file it changes only the lines it owns and keeps the rest byte for byte.
