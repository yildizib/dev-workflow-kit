# devflow

devflow is a workflow tool for solo developers who build a product with an AI coding agent. It takes the work from an idea to a released product in fixed stages, and scripts and git hooks check every step.

> **Status: early development.** The whole flow works, from the product document through epics, hotfixes and releases, with the hooks of Claude Code, Codex and OpenCode, and GitHub as the tracker. `update` and `migrate` for a project that already has devflow, and trackers other than GitHub, are not built yet. The full design is in [docs/devflow-product-plan.md](docs/devflow-product-plan.md).

## The problem

A solo developer is product owner, architect, developer, reviewer and release manager at once. The agent writes the code, but nobody else checks it.

| Problem | What devflow does |
|---|---|
| "Done" means the agent said so | Every acceptance criterion has an ID and is linked to a test result. A script writes the proof, and the proof is valid only for the exact code it ran on. |
| Heavy tests on every change waste time, and skipping them is risky | Checks grow with the step: light QA for a task, medium for an epic, full for a release. |
| The plan drifts away from the code | The plan is Markdown in the repository. Commands write the statuses, and the criteria of a started task change only with your approval. |
| You are interrupted for every push and pull request | You grant rights once. The agent takes a granted step without asking, but only when the proof for it is complete. |
| Secrets end up in commits | Every commit is scanned, code and documents alike. The agent also reads its own changes before it commits. |
| A new session starts from zero | One file records what was done, what is left and the next step. |

## Install

Paste one line into the terminal.

```sh
curl -fsSL https://raw.githubusercontent.com/yildizib/dev-workflow-kit/main/install.sh | sh
```

- macOS on Apple processors
- Linux on x86-64

It checks the package against its checksum, puts the program in `~/.devflow/bin` and links it from `~/.local/bin`. [What the script does](docs/commands.md#install).

## How it works

You decide at a few fixed moments. Between them the agent works alone, and each step opens only when the one before it is proven.

1. **Define.** The agent questions you about the idea and writes the product document. You approve it.
2. **Plan.** Open topics are settled in a brainstorm, then become releases and epics. You approve the plan.
3. **Build.** One epic is open at a time. You approve its tasks once; the agent then takes each one through commit, verify, push, pull request and cleanup.
4. **Close the epic.** The agent reviews the whole epic, and the medium QA runs in the background. You try the demo and accept it.
5. **Release.** The full QA runs on the release branch. You decide whether to ship.

Bugs and new ideas go back into the plan. An urgent bug in a released version takes a shorter hotfix path, which still needs the full QA.

## Quality levels

| Level | Runs before | What it checks |
|---|---|---|
| Commit | every commit | format, lint, compile and secrets, on the staged files only |
| Task: light QA | the merge into the epic branch | the build, the affected tests, the architecture rules |
| Epic: medium QA | the merge into `develop` | everything the epic changed, with functional and screen tests, 80% coverage on changed code, and a dependency scan |
| Release: full QA | every merge into `main` | the whole product |

A check that already has a valid proof for the same code does not run again.

## Branches

devflow follows git flow. Tasks merge into the epic branch, epics into `develop`, and releases into `main`. Git hooks block direct commits to `main`, `develop` and `gh-pages`.

## What it works with

- **Agents:** Claude Code first; Codex and OpenCode later. Rights are enforced only where devflow has an adapter for the agent. The quality checks in the git hooks apply everywhere.
- **Trackers:** local files and GitHub first; GitLab and Jira later. The local files are always the source, and work continues offline or without a remote.
- **Languages:** any, because each project configures its own build, test and lint commands.

## Build from source

You need a current stable Rust on macOS or Linux. There are no other dependencies.

```
cargo build --release
./target/release/devflow --version
```

## Commands

A short tour of the daily loop. [docs/commands.md](docs/commands.md) describes every command, option and rule.

```
devflow init                       # set devflow up in a project
devflow status                     # where the project stands, and the next step
devflow setup check                # run every check command once
devflow product start              # write the product document; then: plan new
devflow epic start E01             # open an epic; the developer approves its tasks
devflow task start E01-T01         # open a task on its own branch
devflow task verify                # run the checks and write the proof
devflow task finish                # merge the task into its epic
devflow epic review                # review the whole epic once its tasks are done
devflow epic verify                # medium QA on a frozen copy of the epic
devflow epic accept                # the developer accepts it, in a terminal of their own
devflow epic close                 # merge the epic into develop
```

| Group | What it does |
|---|---|
| `product`, `brainstorm`, `plan` | the product document, open topics and the plan with its releases and epics |
| `epic`, `task` | the epic and task loop, from start to merge, with proofs and reviews |
| `rights`, `hook`, `setup claude` | what the agent may do without asking, and the hooks of Claude Code that enforce it |
| `session` | one file that tells a new session where the work stopped |
| `sync` | carries the plan to GitHub and shows where the two differ |
| `secrets` | finds secrets in what is staged, and records the review of it |


## Limits

- It prevents mistakes and shortcuts, not bad intent.
- It proves that the agreed tests passed, not that they were the right tests.
- It has no CI server; everything runs on your machine.
- It does not use sub-agents or parallel agents. One agent does all the work.
