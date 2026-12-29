# 0006: Code structure: a pure core with thin layers around it

Status: accepted (2026-12-21)

## Context

The git hooks, the agent adapter and the commands must never decide differently.

## Decision

One crate, four layers:

| Layer | Contains | May use |
|---|---|---|
| `formats` | readers and writers: Markdown plan, configuration, JSON, test result lines | nothing |
| `core` | plan model, status cycle, gates, rights, the decision allow / ask / block; no files, no processes, no clock | `formats` types |
| `adapters` | git, `gh`, files, check commands, the agent tools (one adapter each, Claude Code first; decision record 0009) | `core`, `formats` |
| `cli` | subcommands, output, exit codes | all |

## Consequences

- Gates and rights are tested without a repository.
- A new agent tool or tracker is a new adapter and changes no rule.
- A test in the project checks the direction of the `use` lines.
