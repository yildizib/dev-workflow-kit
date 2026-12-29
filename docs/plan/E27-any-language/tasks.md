# E27 any-language: tasks

## T01 results-of-every-test
status: completed | issue: github#415 | branch: feature/E27-T01-results-of-every-test | pr: #416 (3e03337) | depends: none
Goal: A criterion is proven by the lines that the test command itself writes, for every kind of test.
- [x] E27-T01-C1: The output of `tests`, `functional`, `screen` and `end_to_end` is read for lines `passed <test>`, `failed <test>` and `skipped <test>`; every other line is left alone.
- [x] E27-T01-C2: A criterion is green when a test with its ID passed and none with its ID failed, in all checks that ran; `epic verify` turns an `[epic]` criterion green that only `functional` proves.
- [x] E27-T01-C3: A criterion without a line, or with only a skipped test, stays without a proof and the step is refused with the ID and the form of the line that is missing.
- [x] E27-T01-C4: A check command that ends with an error refuses the step, whatever its lines say, and the checks after it do not run.
- [x] E27-T01-C5: By default `task verify` and `fix verify` run no functional, screen or end-to-end check.
Out of scope: removing the readers of today (T05)
Documents: docs/commands.md, docs/devflow-product-plan.md (section 8)

## T02 check-stages
status: completed | issue: github#421 | branch: feature/E27-T02-check-stages | pr: #422 (a8bc2d9) | depends: T01
Goal: The configuration says when a check runs, and no setting weakens the end of an epic or a release.
- [x] E27-T02-C1: `when:` moves the first stage of a check to `commit`, `task` or `epic`, and the check runs in every later stage too; a check that is not named keeps its default; an unknown check or stage is refused with its line.
- [x] E27-T02-C2: `epic verify` and the full QA of a release run every configured check, whatever `when:` says.
- [x] E27-T02-C3: `tests` with a stage later than `task` is refused with its line.
- [x] E27-T02-C4: A write of `.devflow/config.yml` that changes `when:` is asked to the developer; one that leaves it as it is is not asked for it.
- [x] E27-T02-C5: A functional check that `when:` moves to `task` runs in `task verify`, and its lines prove the criteria of the task.
Out of scope: a stage of its own for the release
Documents: docs/commands.md, docs/devflow-product-plan.md (section 7)

## T03 list-run
status: completed | issue: github#417 | branch: feature/E27-T03-list-run | pr: #418 (6f55b46) | depends: none
Goal: The developer can write down which programs the agent runs without a question, and only the developer changes that list.
- [x] E27-T03-C1: `run:` is read as a list of commands below the key; a project without it has an empty list and works as before.
- [x] E27-T03-C2: An entry with `;`, `&`, `|`, `$`, a backtick, a bracket, a brace, `<`, `>`, a comment sign, a line break, a variable in front, or no words is refused, with its line.
- [x] E27-T03-C3: A write of `.devflow/config.yml` that adds, changes or removes an entry of `run:`, or creates the file with one, is asked to the developer; a write that changes nothing in the list is not asked for it.
- [x] E27-T03-C4: `setup check` names an entry whose program devflow decides by its own rules (`git`, `devflow`, a program of a host), because the entry has no effect.
- [x] E27-T03-C5: `init` writes `run:` into the new configuration with a comment that says what it does and that the developer changes it.
Out of scope: what the list lifts (T04)
Documents: docs/commands.md, docs/devflow-product-plan.md (section 13)

## T04 commands-without-a-question
status: completed | issue: github#419 | branch: feature/E27-T04-commands-without-a-question | pr: #420 (7c7cce8) | depends: T03
Goal: The check commands and the commands of `run:` run without a question, and nothing runs that was not meant.
- [x] E27-T04-C1: A command that is word for word the command of a check of the configuration is not asked; a chained check command is not asked only as a whole line, never one part of it.
- [x] E27-T04-C2: A command whose words begin with the words of an entry of `run:` is not asked, and one that begins with the letters of the entry but another word (`npm testing`, `npm test:e2e` for `npm test`) is asked.
- [x] E27-T04-C3: In a chained command every part is judged on its own: `npm test && curl x` is asked, `npm test; git push --force` is refused, `npm test | sh` is asked.
- [x] E27-T04-C4: A command that cannot be taken apart (`$( )`, a backtick, a variable, a group, a here document, a process) is asked, also when it begins with an entry; a redirection into a protected file is asked as before.
- [x] E27-T04-C5: A variable in front (`NODE_OPTIONS=x npm test`, `PATH=x npm test`) makes the part not match; it is asked.
- [x] E27-T04-C6: The list and the checks lift only a question: a refusal, a step of the developer and a step that needs a right or a proof are decided as before, also for an entry such as `git`.
- [x] E27-T04-C7: With a configuration that cannot be read, nothing is lifted; and the hooks of Codex and OpenCode, which cannot ask, let a lifted command run and refuse the rest.
Out of scope: a list of commands that are always refused
Documents: docs/commands.md, docs/brainstorm/2026-12-28-flows-0-4-0.md

## T05 no-language-in-the-core
status: completed | issue: github#423 | branch: feature/E27-T05-no-language-in-the-core | pr: #424 (3e6099a) | depends: T01, T04
Goal: The program has no special case for a language, a test tool or a report format, Rust included.
- [x] E27-T05-C1: No name of a language tool, a test tool or a report format is in `src/` outside its tests; an architecture test checks it.
- [x] E27-T05-C2: One rule holds for the commands of every language: the checks and `run:` are not asked, the rest is.
- [x] E27-T05-C3: The readers of `cargo test`, JUnit and LCOV are gone; a configuration that still has `results:` is refused with its line and with what takes its place.
- [x] E27-T05-C4: The coverage command gets the threshold for `{threshold}` and the changed files for `{changed_files}`, each file as one safe word, and its exit code alone decides.
- [x] E27-T05-C5: This repository proves its own criteria and its coverage with commands of its own in `scripts/`.
Out of scope: scripts that devflow brings for a language
Documents: docs/commands.md, docs/devflow-product-plan.md (sections 8, 13 and the list of decisions), docs/coding-standards.md

## T06 messages
status: completed | issue: github#425 | branch: feature/E27-T06-messages | pr: #426 (34b25e7) | depends: T04
Goal: The messages around `config.yml` and `setup:` name what is wrong and what ran.
- [x] E27-T06-C1: The question of the hook for a write of `.devflow/config.yml` that cannot be read names the line and the reason (`config.yml:3: unknown key 'x'; ...`), and says whether the old or the new text is the one.
- [x] E27-T06-C2: The question for a command that a readable configuration would have lifted names the line of the error when the configuration cannot be read.
- [x] E27-T06-C3: In the log and in the proof of `epic verify`, the setup has the line `setup  passed` or `setup  failed`, as every check has; a copy that is set up already says `setup  not run: the copy is as it was`.
- [x] E27-T06-C4: The demo of `epic accept` has `setup: <command>` as its step after `git switch`, before the build, and the other steps are numbered after it; without `setup:` it is as before.
Out of scope: other messages (E29)
Documents: docs/commands.md

## T07 not-rust
status: completed | issue: github#427 | branch: feature/E27-T07-not-rust | pr: #428 (b7fa0fb) | depends: T01, T02, T03, T04, T05, T06
Goal: A project in another language goes through the flow with its own tools, and the findings are tried again.
- [ ] E27-T07-C1 [epic]: A project made only of shell scripts (check commands, `setup:`, `run:`, a line for each test) goes through `epic start --approved`, a task with a red test, `task verify`, `epic verify` with an `[epic]` criterion proven by the lines of `functional`, and `epic accept`, and the commands of its checks run through the hook without a question.
- [x] E27-T07-C2 [manual]: In the container of the field test, G05, G06, G07, G09 and G10 are tried again with a Node project, and the result of each is written into the field test note; the log is shown to the developer.
Out of scope: findings of other epics
Documents: docs/brainstorm/2026-12-28-field-test.md
