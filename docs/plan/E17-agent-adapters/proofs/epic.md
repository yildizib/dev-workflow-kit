# E17 agent-adapters: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: d54bb0d2f54b657daa683fdedf40f2679febc11d

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E17-T01-C1 | The adapter reads the events of Codex and writes its answers in the format that the Codex of the day documents; where the model name comes from, and whether the hooks of a project need the trust of the developer, is checked against that version first and written in the guide for adapters. | adapters::agents::codex::tests::e17_t01_c1_codex_fills_the_contract<br>adapters::agents::codex::tests::e17_t01_c1_an_allow_is_no_answer_and_a_block_is_a_deny<br>adapters::agents::codex::patch::tests::e17_t01_c1_text_that_is_no_patch_names_no_file<br>adapters::agents::codex::patch::tests::e17_t01_c1_a_move_and_a_hunk_that_only_adds_cannot_be_seen<br>adapters::agents::codex::tests::e17_t01_c1_codex_reads_the_session_the_model_and_the_tool_of_its_event<br>adapters::agents::codex::patch::tests::e17_t01_c1_a_patch_is_read_file_by_file<br>adapters::agents::codex::tests::e17_t01_c1_codex_sets_up_and_takes_away_its_hooks<br>codex_hooks::e17_t01_c1_a_hook_that_names_no_known_tool_is_refused<br>codex_hooks::e17_t01_c1_the_hook_answers_in_the_format_of_codex_and_an_ask_is_a_deny | green |
| E17-T01-C2 | `devflow setup codex` writes the hooks of devflow into `.codex/hooks.json` beside what is there, and `--remove` takes only them out; a second run changes nothing, and a file that is not understood is refused. | codex_hooks::e17_t01_c2_the_hooks_are_written_beside_what_is_there_and_a_second_run_changes_nothing<br>codex_hooks::e17_t01_c2_a_file_that_is_not_understood_is_never_overwritten | green |
| E17-T01-C3 | Codex cannot ask, so every ask is a block with the reason; the contract tests of E16 run the same events through the Codex adapter and expect the same decisions as for Claude Code. | adapter_contract::e17_t01_c3_codex_cannot_ask_so_an_ask_is_a_block_and_it_says_deny<br>adapter_contract::e17_t01_c3_a_patch_of_several_files_is_as_strict_as_its_strictest_file<br>adapter_contract::e17_t01_c3_codex_gives_the_same_decisions_as_claude_code_for_the_same_events | green |
| E17-T01-C4 | `devflow setup check` and `devflow status` report the hooks of Codex, and say that the developer must review and trust them and that the end of a session has a short timeout. | adapters::agents::codex::tests::e17_t01_c4_the_version_line_says_that_the_hooks_need_review_and_trust<br>codex_hooks::e17_t01_c4_status_and_setup_check_report_the_hooks_and_say_that_trust_is_needed | green |
| E17-T02-C1 | `devflow setup opencode` writes one fixed plugin file in `.opencode/plugins/` that hands the events before and after a tool to `devflow hook`, and `--remove` takes it away; a second run changes nothing, and a file there that devflow did not write is refused. OpenCode 2 has no event for a stop or for the start and end of a session, so the guide says what is not held there. | adapters::agents::opencode::tests::e17_t02_c1_a_file_that_devflow_did_not_write_is_refused_and_never_overwritten<br>adapters::agents::opencode::tests::e17_t02_c1_the_plugin_is_written_whole_and_a_second_run_changes_nothing<br>opencode_hooks::e17_t02_c1_a_file_that_devflow_did_not_write_is_never_overwritten_or_removed<br>opencode_hooks::e17_t02_c1_the_plugin_is_written_a_second_run_changes_nothing_and_remove_takes_it_away | green |
| E17-T02-C2 | The adapter reads the events of the plugin and writes its answers, with the session and the model name of the OpenCode of the day; a block stops the tool call with the reason. | adapters::agents::opencode::tests::e17_t02_c2_a_block_is_a_deny_with_the_reason_and_an_allow_is_no_answer<br>adapters::agents::opencode::tests::e17_t02_c2_opencode_fills_the_contract<br>adapters::agents::opencode::tests::e17_t02_c2_opencode_reads_the_session_the_model_and_the_tool_of_its_event<br>opencode_hooks::e17_t02_c2_the_hook_answers_a_block_for_the_plugin_to_throw | green |
| E17-T02-C3 | What OpenCode asks or allows stays with the `permissions` rules of the developer, which devflow does not write; the plugin only blocks, so an ask is a block with the reason, and the files that could switch the plugin off (`opencode.json`, `opencode.jsonc`, the plugin file) are protected from the hand of the agent. | adapters::agents::opencode::tests::e17_t02_c3_the_files_that_could_switch_the_plugin_off_are_protected<br>adapter_contract::e17_t02_c3_opencode_cannot_ask_so_an_ask_is_a_block_with_the_reason | green |
| E17-T02-C4 | The contract tests run the same events through the OpenCode adapter and expect the same decisions as for Claude Code; `setup check` and `status` report its hooks. | adapter_contract::e17_t02_c4_opencode_gives_the_same_decisions_as_claude_code_for_the_same_events<br>opencode_hooks::e17_t02_c4_status_and_setup_check_report_the_plugin_and_what_is_not_held | green |
| E17-T03-C1 | `init` takes the tools to set up from the developer (`--agent` or the question in the terminal), refuses a name that the registry does not know, and writes the guide file and the hooks of each chosen tool; `migrate kit` does the same when it comes with E10. | init_agents::e17_t03_c1_a_name_that_the_registry_does_not_know_is_refused_and_nothing_is_written<br>init_agents::e17_t03_c1_several_tools_are_named_by_commas_or_by_more_flags<br>init_agents::e17_t03_c1_the_chosen_tools_get_their_guide_and_their_hooks_in_the_first_commit<br>init_agents::e17_t03_c1_a_project_with_commits_gets_the_hooks_beside_what_its_hooks_file_holds | green |
| E17-T03-C2 | Without a choice, a project that uses Claude Code gets what it got before. | init_agents::e17_t03_c2_without_a_choice_a_project_gets_what_it_got_before | green |
| E17-T04-C1 [manual] | In a real session of Codex, a write on the guide file and a push to `main` are denied, and a step that only the developer may run is refused to the agent. |  | yes |
| E17-T04-C2 [manual] | The same in a real session of OpenCode. |  | yes |
| E17-T04-C3 [manual] | In each tool, a right that the developer granted passes without a question. |  | yes |
| E17-T04-C4 [manual] | In each tool, the commands of the agent do not come from an interactive terminal; `setup check` warns when that is not shown. |  | yes |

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

1. `git switch epic/E17-agent-adapters`; the code has the fingerprint d54bb0d2f54b657daa683fdedf40f2679febc11d.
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
- coverage of the changed code: the tests reach 2842 of 3103 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: d54bb0d2f54b657daa683fdedf40f2679febc11d
