# E01 skeleton: tasks

## T01 project-setup
status: completed | issue: | branch: feature/E01-T01-project-setup | pr: #83 (7851b4d) | depends: none
Goal: The program builds and answers its first commands.
- [ ] E01-T01-C1: `devflow --version` prints the version and exits with 0.
- [ ] E01-T01-C2: An unknown command exits with 2 and names `devflow help`.
- [ ] E01-T01-C3: A dependency in `Cargo.toml` turns the tests red.
Out of scope: reading any project file
Documents: README (how to build), `AGENTS.md` (first version: product, language, how to start, references)

## T02 check-commands
status: completed | issue: | branch: feature/E01-T02-check-commands | pr: #84 (b8aee11) | depends: T01
Goal: Every check of this project has a command that runs, from the first code on.
- [ ] E01-T02-C1: A `use` line against the direction of the layers turns the tests red.
- [ ] E01-T02-C2 [manual]: The commands for format, lint, unused imports, compile, build, tests, architecture rules, functional tests and coverage are in `.devflow/config.yml`, and each ran once; the developer sees the output.
- [ ] E01-T02-C3 [manual]: The developer decides whether screen tests and the dependency scan are "not applicable" here, with the reason.
Out of scope: reading the configuration (E02), the secret scan (E03)
Documents: `AGENTS.md` (how to test)

## T03 agent-mark-spike
status: completed | issue: github#86 | branch: feature/E01-T03-agent-mark-spike | pr: #91 (5c2df55) | depends: T01
Goal: We know how the agent's commands are marked and where the model name comes from.
- [ ] E01-T03-C1 [manual]: Decision record 0007 answers, from a trial with Claude Code: how a command of the agent is marked, how `git commit` inside it sees the mark, where the model name comes from, and what happens when it is unknown.
Out of scope: the adapter itself (E07)
Documents: decision record 0007

## T04 plan-reader
status: completed | issue: github#87 | branch: feature/E01-T04-plan-reader | pr: #92 (12d8615) | depends: T02
Goal: devflow understands `plan.md`.
- [ ] E01-T04-C1: Releases and epics are read with their status, order and dependencies.
- [ ] E01-T04-C2: An unknown status or a broken epic heading is refused with file and line.
- [ ] E01-T04-C3: The `plan.md` of this repository is read without an error.
Out of scope: checking the rules of a plan (E04), writing
Documents: none

## T05 tasks-reader
status: completed | issue: github#88 | branch: feature/E01-T05-tasks-reader | pr: #93 (7ce7e44) | depends: T04
Goal: devflow understands `tasks.md`.
- [ ] E01-T05-C1: Tasks are read with status, dependencies and criteria, including `[epic]`, `[manual]` and the tick.
- [ ] E01-T05-C2: A criterion ID that does not belong to its task is refused with file and line.
Out of scope: writing, checking the rules of an epic (E04)
Documents: none

## T06 git-adapter
status: completed | issue: github#89 | branch: feature/E01-T06-git-adapter | pr: #95 (9ea679d) | depends: T02
Goal: devflow knows where it is.
- [ ] E01-T06-C1: The root of the repository and the branch are found from a subfolder.
- [ ] E01-T06-C2: A path with spaces and non-ASCII characters works.
- [ ] E01-T06-C3: Outside a repository the command exits with 2 and says why.
Out of scope: commands that change a repository
Documents: none

## T07 status-command
status: completed | issue: github#90 | branch: feature/E01-T07-status-command | pr: #96 (a4e659e) | depends: T05, T06
Goal: `devflow status` shows where the project stands.
- [ ] E01-T07-C1 [epic]: In a real repository `devflow status` shows the branch, the releases, the epics with their status, and the tasks of the open epic.
- [ ] E01-T07-C2: Without a plan it says so and names the next step.
- [ ] E01-T07-C3: `status` changes no file.
Out of scope: proofs, cleanup, trackers, the next task
Documents: README (status command)
