# Agent guide

The first file an agent reads in this repository. It points to the rest and does not repeat it.

## Product

devflow is a workflow tool for a solo developer who builds a product with an AI coding agent. It takes the work from an idea to a release in fixed stages, and scripts and hooks check every step.

One program in Rust, standard library only, for macOS and Linux.

## Rules of this project

The rules in the devflow part below hold too.

- devflow cannot run its own flow yet, so ask the developer before a commit, push, pull request or merge.
- Work on the open epic and its tasks only. The criteria of a started task change only with the developer's approval.
- Everything in the repository is written in English.
- The devflow part below and `.devflow/version` are written from `src/core/kit/`. Change them there first; a test compares them.

## Build and run

```
cargo build
DEVFLOW_HANDOVER=off cargo run -- help
```

A devflow hands over to the copy `.devflow/bin/devflow` of the project it runs in. `DEVFLOW_HANDOVER=off` runs the program that was just built instead.

The git hooks run that copy too, so it has to be renewed after a change of devflow that the hooks need. The same two commands switch the hooks on in a fresh clone:

```
rm -rf .devflow/bin
cargo run --release -- status
```

With the hooks on, an agent reads what it has staged with `devflow secrets review` before it commits. No hook is ever skipped with `--no-verify`.

Before a task is called done, every check passes: `DEVFLOW_HANDOVER=off cargo run -- setup check`. Coverage needs `rustup component add llvm-tools` once.

- Unit tests: beside the code
- Functional tests, which run the real program: `tests/functional/`
- Architecture rules (layers, no dependencies): `tests/architecture/`

The same checks on a copy of the source, away from the state of this machine: `scripts/test-macos.sh` (own tmux server, home, git configuration and target folder) and `scripts/test-linux.sh` (a Docker container that gets the copy on its input and is removed at its end). Both exit with an error and name the checks that failed. They take minutes; run them on the final code of an epic, not after every change.

## References

- Design and rules of the flow: `docs/devflow-product-plan.md`
- Releases and epics: `docs/plan/plan.md`; the open epic: its folder in `docs/plan/`
- Coding standards: `docs/coding-standards.md`
- Decision records: `docs/architecture/adr/`

<!-- devflow:start (written by devflow; the project part goes outside this block) -->
## devflow

This project is built with devflow, which checks every step.

- One agent: no sub-agents, no parallel agents.
- No commit or push to `main`, `develop` or `gh-pages`.
- Never claim a check passed without running it. Never write a proof by hand.
- No secrets in code, documents or messages.
- When a right is missing, ask the developer.
- Never edit the files of devflow by hand: `.devflow/version` and this part.

Commands: `devflow status` shows where the project stands, `devflow setup check` what is missing.

- Plan: `docs/plan/`
- Where the work stopped: `docs/session.md`, when it exists
- The command of every check: `.devflow/config.yml`
<!-- devflow:end -->
