# E16 agent-core: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: bf175053a258d4b95bb0080e6f5fe89d51d037a3

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E16-T01-C1 | `src/core` holds the neutral event (session start, session end, before a tool, after a tool, stop), the tool kinds `shell`, `edit`, `subagent` and `other` with what each carries (the command; the file and its new content; nothing more), and the decision allow, ask or block with its reason. | core::agent::tests::e16_t01_c1_a_hook_of_git_is_no_event_of_an_agent<br>core::agent::tests::e16_t01_c1_a_shell_and_an_edit_carry_only_the_command_or_the_file_and_its_content<br>core::agent::tests::e16_t01_c1_a_tool_without_a_rule_is_asked_by_its_name<br>core::agent::tests::e16_t01_c1_another_agent_is_blocked_with_its_reason<br>core::agent::tests::e16_t01_c1_the_hooks_of_an_agent_are_the_five_events | green |
| E16-T01-C2 | The functions of the core that today decide for a step of the agent (`steps`, `edits`) take these types, and their unit tests pass with the same expectations. | core::edits::tests::e16_t01_c2_an_edit_is_decided_for_the_neutral_edit_and_the_old_content<br>core::steps::tests::e16_t01_c2_a_step_is_decided_for_the_neutral_shell | green |
| E16-T01-C3 | A decision record names the format and says that it is internal for now. | core::agent::tests::e16_t01_c3_a_decision_record_names_the_format_and_says_that_it_is_internal | green |
| E16-T02-C1 | The contract in `src/core` names what an adapter gives: whether it can ask, the map of its tool names to the tool kinds, the files that it protects, its guide file, and how it sets up and takes away its hooks. | adapters::agents::claude::tests::e16_t02_c1_claude_code_fills_the_contract<br>adapters::agents::claude::tests::e16_t02_c1_claude_code_sets_up_and_takes_away_its_hooks_through_the_contract<br>core::adapter::tests::e16_t02_c1_the_contract_gives_what_the_core_needs_to_know_of_a_tool | green |
| E16-T02-C2 | The registry in `src/adapters` lists the adapters by name, and a name that is not in it is refused with the names that exist. | adapters::agents::tests::e16_t02_c2_a_name_that_is_not_in_the_registry_is_refused_with_the_names_that_exist<br>adapters::agents::tests::e16_t02_c2_the_registry_lists_the_adapters_by_name | green |
| E16-T02-C3 | The core turns an ask into a block with the reason when the adapter cannot ask, and this is tested once, in the core, with a test adapter that cannot ask. | core::adapter::tests::e16_t02_c3_an_ask_is_a_block_with_the_reason_when_the_tool_cannot_ask<br>core::adapter::tests::e16_t02_c3_a_tool_that_can_ask_keeps_its_ask_and_the_other_answers_stay | green |
| E16-T02-C4 | The protected files that the core uses are the union over every registered adapter, tested with two test adapters. | adapters::agents::tests::e16_t02_c4_the_protected_files_that_the_core_uses_come_from_the_registry<br>core::adapter::tests::e16_t02_c4_one_tool_cannot_switch_off_the_hooks_of_another<br>core::adapter::tests::e16_t02_c4_the_protected_files_are_the_union_of_every_adapter_each_once | green |
| E16-T03-C1 | Decision record 0007 is rewritten for any tool: what an adapter must give (a mark, or another way to tell), where the model name comes from, and what holds for a tool that sets no mark (terminal only, a token from the adapter, or both); the record names the choice and why. | core::adapter::tests::e16_t03_c1_decision_record_0007_is_written_for_any_tool | green |
| E16-T03-C2 | `agent::is_running()` asks the registered adapters, and a command counts as the agent's when the mark of any registered adapter is on it (the union over every adapter); the nine places that use it (`epic accept`, `task finish` approval, `rights grant`, the AI tag of `epic start`, `epic close`, `task finish` and `sync push`, `secrets`, the git hook) keep their behaviour with the mark of Claude Code. | adapters::agents::claude::tests::e16_t03_c2_claude_code_names_its_mark<br>core::adapter::tests::e16_t03_c2_a_command_is_the_agents_when_the_mark_of_any_adapter_is_on_it | green |
| E16-T03-C3 | With the variable of Claude Code removed, the steps that only the developer may run are refused when no terminal is there, as before; with a test adapter that sets no mark, the same steps stay refused to its commands under the rule that the record names. | core::adapter::tests::e16_t03_c3_a_tool_without_a_mark_leaves_only_the_terminal_to_tell_the_agent<br>core::adapter::tests::e16_t03_c3_the_mark_of_a_tool_refuses_the_steps_of_the_developer_also_at_a_terminal | green |
| E16-T03-C4 | The session and the model name are read out of the event by the adapter of the tool, and the hook records them as before; the core does not read them. What the git hook does not do with the record yet (compare the tag of a commit with it, refuse a commit when no model is recorded) is written down as a debt in `docs/plan/debts.md`. | adapters::agents::claude::tests::e16_t03_c4_claude_code_reads_the_session_and_the_model_out_of_its_event<br>adapters::agents::claude::tests::e16_t03_c4_an_event_without_a_session_or_a_model_names_nobody | green |
| E16-T04-C1 | The reading of the JSON that Claude Code sends and the writing of its answers (`hookSpecificOutput`, `permissionDecision`, `additionalContext`), the tool names (`Bash`, `Edit`, `Write`, `MultiEdit`, `NotebookEdit`, `Task`, `Agent`) and the model file for the session are in the Claude Code adapter in `src/adapters`; `src/cli/hook` only asks the registry. | adapters::agents::claude::tests::e16_t04_c1_a_multi_edit_is_the_replacements_one_after_the_other<br>adapters::agents::claude::tests::e16_t04_c1_claude_code_writes_its_answers_in_its_own_format<br>adapters::agents::claude::tests::e16_t04_c1_claude_code_reads_the_tool_of_its_event_in_the_words_of_devflow | green |
| E16-T04-C2 | `.claude/settings.json` (also `settings.local.json`), `CLAUDE.md`, the event table of the hooks, `$CLAUDE_PROJECT_DIR` and the check of the Claude Code version are in the adapter; `core/agent_hooks.rs`, `core/edits.rs`, `core/kit.rs` and `core/checks.rs` name none of them and get them from the contract. | adapters::agents::claude::tests::e16_t04_c2_the_files_of_claude_code_are_named_by_its_adapter_and_by_no_rule_of_the_core | green |
| E16-T04-C3 | The functional tests of the Claude hooks (`claude_hooks`, `hook_tool`, `hook_edit`, `hook_secrets`, `hook_message`, `hook_events`, `hook_bypass`, `init_existing`) pass without a change of their expectations. | hook_tool::e16_t04_c3_the_hook_reads_and_answers_through_the_adapter_of_claude_code | green |
| E16-T04-C4 | The command `devflow setup claude` and its `--remove` write and take away exactly the entries that they did before. | adapters::agents::claude::tests::e16_t04_c4_the_hooks_are_written_and_taken_away_as_before | green |
| E16-T05-C1 | `devflow setup <agent> [--remove]` runs the setup of the adapter with that name; `devflow help` lists the names from the registry; an unknown name is refused with the names that exist. | cli::tests::e16_t05_c1_help_lists_the_agents_of_the_registry<br>cli::tests::e16_t05_c1_an_agent_that_is_not_known_is_refused_with_the_names_that_are<br>claude_hooks::e16_t05_c1_setup_runs_the_adapter_with_that_name_and_refuses_others | green |
| E16-T05-C2 | `devflow setup check` reports each registered adapter in its own part (hooks, version, what is missing), and the part of Claude Code says what it said before. | adapters::agents::tests::e16_t05_c2_every_adapter_of_the_registry_can_be_checked<br>claude_hooks::e16_t05_c2_setup_check_reports_each_adapter_in_a_part_of_its_own | green |
| E16-T05-C3 | `devflow status` says for every registered adapter whether its hooks are in place and, when none is, that the rights are enforced in no tool. | claude_hooks::e16_t05_c3_status_names_the_adapters_whose_hooks_are_set_up_or_not | green |
| E16-T05-C4 | `init` and `migrate kit` take the set of adapters to set up from the registry and keep their present result for a project that uses Claude Code. | adapters::agents::tests::e16_t05_c4_the_guides_of_a_new_project_come_from_the_registry | green |
| E16-T06-C1 | An architecture test fails when a file under `src/core` names an agent tool, one of its files, one of its variables or one of its tools; the names come from the registry and from a short list in the test. | agent_names::e16_t06_c1_a_name_of_a_tool_in_the_core_is_found<br>agent_names::e16_t06_c1_the_tag_of_a_model_is_no_name_of_a_tool<br>agent_names::e16_t06_c1_no_file_of_the_core_names_an_agent_tool | green |
| E16-T06-C2 | Contract tests run the same sequence of events through the Claude Code adapter and through a test adapter and expect the same decisions for allow, ask, block, the protected files and the sub-agent ban. | adapter_contract::e16_t06_c2_a_tool_that_cannot_ask_has_every_ask_turned_into_a_block<br>adapter_contract::e16_t06_c2_the_files_of_every_tool_are_protected_whichever_tool_is_at_work<br>adapter_contract::e16_t06_c2_the_same_events_give_the_same_decisions_in_the_words_of_two_tools | green |
| E16-T06-C3 | A short guide, `docs/agent-adapters.md`, lists what a new adapter has to give and the steps to add one; the test adapter of C2 is its example. | agent_names::e16_t06_c3_the_guide_for_a_new_adapter_names_what_the_contract_asks | green |
| E16-T06-C4 [manual] | The developer saw `scripts/test-macos.sh` and `scripts/test-linux.sh` green on the final code of the epic. |  | yes |

## Checks

| Check | Result |
|---|---|
| format | passed |
| lint | passed |
| unused_imports | passed |
| compile | passed |
| build | passed |
| tests | passed |
| architecture | passed |
| functional | passed |
| screen | not applicable: a command-line tool has no screens |
| end_to_end | passed |
| coverage | passed |
| dependency_scan | not applicable: there are no dependencies, and a test keeps it so |

## Result

verified

## Demo

How to start it, on a clean copy of the epic:

1. `git switch epic/E16-agent-core`; the code has the fingerprint bf175053a258d4b95bb0080e6f5fe89d51d037a3.
2. Build it: `cargo build --release`
3. Run the whole suite: `cargo test`

What was tried, for each criterion that shows the epic as a whole:

- no criterion is marked `[epic]`; every criterion of the tasks ran again above.

What came out:

- format: passed
- lint: passed
- unused_imports: passed
- compile: passed
- build: passed
- tests: passed
- architecture: passed
- functional: passed
- screen: not applicable: a command-line tool has no screens
- end_to_end: passed
- coverage: passed
- dependency_scan: not applicable: there are no dependencies, and a test keeps it so
- coverage of the changed code: the tests reach 4645 of 5001 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: bf175053a258d4b95bb0080e6f5fe89d51d037a3
