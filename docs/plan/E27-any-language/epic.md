# E27 any-language

Status: accepted (2026-12-29)

Issue: github#414

Goal: A project in any language proves its criteria with every kind of test, and its everyday commands run without a question.

Out of scope: adapters for languages; rules for the tools of a language in the program

## Epic criteria

- The results of `tests`, `functional`, `screen` and `end_to_end` are read from the lines `passed`, `failed` and `skipped` of their commands, and a criterion that only a functional, screen or end-to-end test can prove turns green at `epic verify`.
- The configuration says in which stage a check runs first, and the end of an epic and a release still run every check.
- The checks of the configuration and the commands of the list `run:` run without a question, in Claude Code, Codex and OpenCode, and nothing else that the agent writes runs because of them.
- A change of `run:` or `when:` by an agent is always asked to the developer.
- The program names no tool of a language, no test tool and no report format, Rust included. A check command that ends with an error refuses the step at once.
- A configuration that cannot be read is asked with its line, and the setup of a copy has its name in the log, in the proof and in the demo of the acceptance.
- A project that is not written in Rust goes through the flow with its own tools.

## Decisions

- The program knows the stages, the order of the checks and how a result is read. Everything about a language stands in the configuration. There is no special case for Rust and no language adapter.
- `when:` names the first stage of a check: `commit`, `task` or `epic`. It runs in every later stage too. A check that is not named keeps its default. `tests` runs at the end of a task at the latest, because it proves the criteria of the task.
- The command of a project writes one line for each test: `passed <test>`, `failed <test>` or `skipped <test>`. The project turns the output of its tool into these lines. The criteria look into all checks that ran.
- The exit code says whether a check is OK; the lines only say which criterion a test proves.
- Coverage is decided by the command of the project, which gets the threshold and the changed files. devflow does not check the number itself.
- A functional, screen or end-to-end check without such lines does not fail for that; a criterion that needed it stays without a proof and stops the epic.
- `run:` is a list of command prefixes that only the developer changes. The match is by words, never by letters.
- A check command is lifted word for word. A chained one is lifted only as a whole line. In any other chained command every part is judged on its own.
- `run:` and the checks only lift the question for an unknown program. They never lift a refusal, a step of the developer or a step that needs a right or a proof.
- A variable in front of a command is asked, unless the check command is written with it.
- The demo of `epic accept` runs `setup:` before its other steps.

## Change log
