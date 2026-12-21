# Agent guide

The first file an agent reads in this repository. It points to the rest and does not repeat it.

## Product

devflow is a workflow tool for a solo developer who builds a product with an AI coding agent. It takes the work from an idea to a release in fixed stages, and scripts and hooks check every step.

One program in Rust, standard library only, for macOS and Linux.

## Rules

- One agent: no sub-agents, no parallel agents.
- No direct commit or push to `main`, `develop` or `gh-pages`.
- Work on the open epic and its tasks only. The criteria of a started task change only with the developer's approval.
- Never claim a check passed without running it. Never write a proof by hand.
- No secrets in code, documents or messages.
- Everything in the repository is written in English.
- devflow cannot run its own flow yet, so ask the developer before a commit, push, pull request or merge.

## Build and run

```
cargo build
DEVFLOW_HANDOVER=off cargo run -- help
```

A devflow hands over to the copy in `.devflow/bin/` of the project it runs in. `DEVFLOW_HANDOVER=off` runs the program that was just built instead.

Every check has its command in `.devflow/config.yml`. Before a task is called done, all of them run and pass. Coverage needs `rustup component add llvm-tools` once.

- Unit tests: beside the code
- Functional tests, which run the real program: `tests/functional/`
- Architecture rules (layers, no dependencies): `tests/architecture/`

## References

- Design and rules of the flow: `docs/devflow-product-plan.md`
- Releases and epics: `docs/plan/plan.md`; the open epic: `docs/plan/E02-install/`
- Coding standards: `docs/coding-standards.md`
- Decision records: `docs/architecture/adr/`
