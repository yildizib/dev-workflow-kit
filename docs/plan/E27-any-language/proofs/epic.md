# E27 any-language: proof

Written by `devflow epic verify` on 2026-12-29. It is never edited by hand.

Fingerprint: 7222528824e2767d87b2bc8dcbfbd774b3fb5f13

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E27-T01-C1 | The output of `tests`, `functional`, `screen` and `end_to_end` is read for lines `passed <test>`, `failed <test>` and `skipped <test>`; every other line is left alone. | formats::test_results::lines::tests::e27_t01_c1_only_the_lines_of_a_test_are_read | green |
| E27-T01-C2 | A criterion is green when a test with its ID passed and none with its ID failed, in all checks that ran; `epic verify` turns an `[epic]` criterion green that only `functional` proves. | epic_verify::e27_t01_c2_a_functional_test_alone_proves_the_criterion_of_the_epic<br>task_verify::e27_t01_c2_a_line_proves_the_criterion_and_a_failed_one_wins | green |
| E27-T01-C3 | A criterion without a line, or with only a skipped test, stays without a proof and the step is refused with the ID and the form of the line that is missing. | task_verify::e27_t01_c3_a_criterion_without_a_line_is_named_with_the_line_it_needs | green |
| E27-T01-C4 | A check command that ends with an error refuses the step, whatever its lines say, and the checks after it do not run. | task_verify::e27_t01_c4_the_first_error_refuses_and_nothing_runs_after_it | green |
| E27-T01-C5 | By default `task verify` and `fix verify` run no functional, screen or end-to-end check. | fix::e27_t01_c5_a_fix_epic_runs_no_functional_screen_or_end_to_end_check<br>task_verify::e27_t01_c5_a_task_runs_no_functional_screen_or_end_to_end_check | green |
| E27-T02-C1 | `when:` moves the first stage of a check to `commit`, `task` or `epic`, and the check runs in every later stage too; a check that is not named keeps its default; an unknown check or stage is refused with its line. | core::checks::tests::e27_t02_c1_a_check_runs_in_its_first_stage_and_in_every_later_one<br>core::checks::tests::e27_t02_c1_a_check_that_is_not_named_keeps_its_default<br>formats::config::tests::e27_t02_c1_an_unknown_check_or_stage_is_refused_with_its_line<br>formats::config::tests::e27_t02_c1_when_names_the_first_stage_of_a_check<br>hook_checks::e27_t02_c1_a_commit_runs_the_checks_that_when_moved_to_it_and_not_the_ones_moved_away<br>task_verify::e27_t02_c1_an_unknown_check_or_stage_in_when_is_refused_with_file_and_line<br>task_verify::e27_t02_c1_when_moves_a_check_into_and_out_of_the_stages_of_a_task | green |
| E27-T02-C2 | `epic verify` and the full QA of a release run every configured check, whatever `when:` says. | epic_verify::e27_t02_c2_epic_verify_runs_every_check_whatever_when_says<br>release::e27_t02_c2_the_full_qa_of_a_release_runs_every_check_whatever_when_says | green |
| E27-T02-C3 | `tests` with a stage later than `task` is refused with its line. | formats::config::tests::e27_t02_c3_tests_later_than_task_is_refused_with_its_line<br>task_verify::e27_t02_c3_tests_later_than_task_is_refused_with_its_line | green |
| E27-T02-C4 | A write of `.devflow/config.yml` that changes `when:` is asked to the developer; one that leaves it as it is is not asked for it. | core::edits::tests::e27_t02_c4_every_change_of_when_is_asked<br>core::edits::tests::e27_t02_c4_a_write_that_leaves_when_as_it_is_is_not_asked_for_it<br>hook_edit::e27_t02_c4_a_change_of_when_is_asked_and_a_write_that_keeps_it_is_not | green |
| E27-T02-C5 | A functional check that `when:` moves to `task` runs in `task verify`, and its lines prove the criteria of the task. | task_verify::e27_t02_c5_a_functional_check_moved_to_task_proves_the_criteria_of_the_task | green |
| E27-T03-C1 | `run:` is read as a list of commands below the key; a project without it has an empty list and works as before. | formats::config::tests::e27_t03_c1_run_is_read_as_a_list_of_commands_and_a_project_without_it_has_none | green |
| E27-T03-C2 | An entry with `;`, `&`, `\|`, `$`, a backtick, a bracket, a brace, `<`, `>`, a comment sign, a line break, a variable in front, or no words is refused, with its line. | formats::config::tests::e27_t03_c2_the_message_names_the_sign_and_a_line_break_or_no_words_is_refused<br>formats::config::tests::e27_t03_c2_an_entry_that_is_more_than_a_program_and_its_words_is_refused_with_its_line | green |
| E27-T03-C3 | A write of `.devflow/config.yml` that adds, changes or removes an entry of `run:`, or creates the file with one, is asked to the developer; a write that changes nothing in the list is not asked for it. | core::edits::tests::e27_t03_c3_every_change_of_the_list_run_is_asked_and_no_other_is<br>hook_edit::e27_t03_c3_a_change_of_the_list_run_is_asked_through_the_hook_and_a_free_one_is_not<br>hook_edit::e27_t03_c3_a_write_that_leaves_the_list_as_it_is_is_not_asked | green |
| E27-T03-C4 | `setup check` names an entry whose program devflow decides by its own rules (`git`, `devflow`, a program of a host), because the entry has no effect. | core::steps::tests::e27_t03_c4_an_entry_of_the_list_run_is_found_when_devflow_decides_its_program<br>setup::e27_t03_c4_a_list_without_such_an_entry_or_no_list_says_nothing<br>setup::e27_t03_c4_an_entry_of_run_that_devflow_decides_itself_is_named_and_changes_no_exit | green |
| E27-T03-C5 | `init` writes `run:` into the new configuration with a comment that says what it does and that the developer changes it. | core::kit::tests::e27_t03_c5_the_new_configuration_has_the_list_run_empty_with_its_comment<br>init::e27_t03_c5_init_writes_the_list_run_with_a_comment_and_the_file_is_read | green |
| E27-T04-C1 | A command that is word for word the command of a check of the configuration is not asked; a chained check command is not asked only as a whole line, never one part of it. | core::steps::tests::e27_t04_c1_a_check_with_a_variable_in_front_is_lifted_only_as_the_whole_line<br>core::steps::tests::e27_t04_c1_a_command_that_is_a_check_of_the_configuration_is_not_asked<br>core::steps::tests::e27_t04_c1_a_chained_check_is_not_asked_only_as_a_whole_line<br>hook_lift::e27_t04_c1_a_check_command_runs_without_a_question_and_only_as_a_whole_line | green |
| E27-T04-C2 | A command whose words begin with the words of an entry of `run:` is not asked, and one that begins with the letters of the entry but another word (`npm testing`, `npm test:e2e` for `npm test`) is asked. | core::steps::tests::e27_t04_c2_a_bang_is_a_plain_word<br>core::steps::tests::e27_t04_c2_the_first_entry_that_fits_lifts_and_the_others_do_not_matter<br>core::steps::tests::e27_t04_c2_the_words_of_an_entry_are_matched_as_whole_words<br>core::steps::tests::e27_t04_c2_an_entry_with_a_sign_of_the_shell_inside_never_matches<br>hook_lift::e27_t04_c2_a_command_that_begins_with_the_words_of_an_entry_runs_without_a_question | green |
| E27-T04-C3 | In a chained command every part is judged on its own: `npm test && curl x` is asked, `npm test; git push --force` is refused, `npm test \| sh` is asked. | core::steps::tests::e27_t04_c3_every_part_of_a_chain_is_judged_on_its_own<br>hook_lift::e27_t04_c3_every_part_of_a_chain_is_judged_on_its_own | green |
| E27-T04-C4 | A command that cannot be taken apart (`$( )`, a backtick, a variable, a group, a here document, a process) is asked, also when it begins with an entry; a redirection into a protected file is asked as before. | core::steps::tests::e27_t04_c4_a_command_that_cannot_be_taken_apart_is_asked_with_an_entry<br>core::steps::tests::e27_t04_c4_a_redirection_into_a_protected_file_is_asked_as_before<br>hook_lift::e27_t04_c4_a_command_that_cannot_be_taken_apart_is_asked_with_an_entry | green |
| E27-T04-C5 | A variable in front (`NODE_OPTIONS=x npm test`, `PATH=x npm test`) makes the part not match; it is asked. | core::steps::tests::e27_t04_c5_a_variable_in_front_makes_the_part_not_match<br>core::steps::tests::e27_t04_c5_an_entry_of_a_wrapper_or_a_shell_lifts_no_more_than_a_script<br>core::steps::tests::e27_t04_c5_a_variable_set_in_a_part_before_lifts_nothing<br>core::steps::tests::e27_t04_c5_a_wrapper_or_a_background_makes_the_part_not_match<br>hook_lift::e27_t04_c5_a_variable_or_a_wrapper_in_front_makes_the_part_not_match | green |
| E27-T04-C6 | The list and the checks lift only a question: a refusal, a step of the developer and a step that needs a right or a proof are decided as before, also for an entry such as `git`. | core::steps::tests::e27_t04_c6_a_program_with_a_question_of_its_own_is_asked_with_an_entry<br>core::steps::tests::e27_t04_c6_a_step_that_needs_a_right_or_a_proof_still_does<br>core::steps::tests::e27_t04_c6_an_entry_does_not_lift_a_known_program_into_a_refusal<br>core::steps::tests::e27_t04_c6_a_step_of_the_developer_stays_with_an_entry<br>core::steps::tests::e27_t04_c6_a_refusal_stays_with_an_entry_for_git<br>hook_lift::e27_t04_c6_an_entry_lifts_only_the_question_for_an_unknown_program | green |
| E27-T04-C7 | With a configuration that cannot be read, nothing is lifted; and the hooks of Codex and OpenCode, which cannot ask, let a lifted command run and refuse the rest. | core::steps::tests::e27_t04_c7_without_a_list_and_without_checks_nothing_is_lifted<br>hook_lift::e27_t04_c7_the_configuration_read_is_the_one_of_the_project_of_the_command<br>hook_lift::e27_t04_c7_a_configuration_that_cannot_be_read_lifts_nothing<br>hook_lift::e27_t04_c7_a_tool_that_cannot_ask_lets_a_lifted_command_run_and_refuses_the_rest | green |
| E27-T05-C1 | No name of a language tool, a test tool or a report format is in `src/` outside its tests; an architecture test checks it. | core::secrets::tests::e27_t05_c1_the_lock_files_of_every_tool_are_known_by_their_ending<br>no_language::e27_t05_c1_a_name_inside_another_word_is_no_name<br>no_language::e27_t05_c1_a_planted_name_is_found<br>no_language::e27_t05_c1_no_file_of_src_names_a_tool_of_a_language<br>no_language::e27_t05_c1_the_build_facts_of_devflow_and_the_tests_are_left_out<br>no_language::e27_t05_c1_the_cut_of_the_tests_hides_no_code<br>no_language::e27_t05_c1_the_text_of_the_kit_is_checked_too | green |
| E27-T05-C2 | One rule holds for the commands of every language: the checks and `run:` are not asked, the rest is. | core::steps::tests::e27_t05_c2_a_check_or_an_entry_lifts_only_the_question<br>core::steps::tests::e27_t05_c2_a_program_of_a_language_is_asked_as_any_unknown_program<br>core::steps::tests::e27_t05_c2_the_same_rule_lifts_the_commands_of_every_language<br>hook_lift::e27_t05_c2_the_commands_of_every_language_follow_one_rule | green |
| E27-T05-C3 | The readers of `cargo test`, JUnit and LCOV are gone; a configuration that still has `results:` is refused with its line and with what takes its place. | formats::config::tests::e27_t05_c3_a_configuration_with_results_is_refused_with_its_line_and_what_takes_its_place<br>setup::e27_t05_c3_a_configuration_with_results_is_refused_with_its_line | green |
| E27-T05-C4 | The coverage command gets the threshold for `{threshold}` and the changed files for `{changed_files}`, each file as one safe word, and its exit code alone decides. | core::checks::tests::e27_t05_c4_only_the_command_of_coverage_gets_the_threshold_and_the_files<br>core::coverage::tests::e27_t05_c4_a_file_with_a_dash_is_no_option<br>core::coverage::tests::e27_t05_c4_the_threshold_and_the_files_are_put_in_their_places<br>formats::config::tests::e27_t05_c4_a_place_of_the_files_in_quotes_is_refused_with_its_line<br>formats::config::tests::e27_t05_c4_the_place_of_the_files_stands_alone<br>epic_verify::e27_t05_c4_each_changed_file_is_one_word_whatever_its_name<br>epic_verify::e27_t05_c4_the_coverage_command_gets_the_threshold_and_the_changed_files<br>epic_verify::e27_t05_c4_the_exit_code_of_the_coverage_command_alone_decides<br>release::e27_t05_c4_release_verify_gives_the_coverage_command_what_changed_since_the_last_release<br>setup::e27_t05_c4_setup_check_gives_the_coverage_command_the_threshold_and_no_file<br>setup::e27_t05_c4_the_exit_code_of_the_coverage_command_alone_decides<br>task_verify::e27_t05_c4_a_coverage_check_of_a_task_gets_what_the_task_changed | green |
| E27-T05-C5 | This repository proves its own criteria and its coverage with commands of its own in `scripts/`. | own_checks::e27_t05_c5_the_configuration_names_the_scripts_of_this_repository<br>own_checks::e27_t05_c5_the_script_of_the_tests_writes_a_line_for_each_test_and_keeps_the_exit_code<br>own_checks::e27_t05_c5_the_script_of_the_coverage_decides_by_the_threshold_and_the_changed_files | green |
| E27-T06-C1 | The question of the hook for a write of `.devflow/config.yml` that cannot be read names the line and the reason (`config.yml:3: unknown key 'x'; ...`), and says whether the old or the new text is the one. | core::edits::tests::e27_t06_c1_a_text_that_cannot_be_read_is_asked_with_its_line_and_which_text_it_is<br>hook_edit::e27_t06_c1_a_write_that_cannot_be_read_is_asked_with_its_line_and_which_text_it_is | green |
| E27-T06-C2 | The question for a command that a readable configuration would have lifted names the line of the error when the configuration cannot be read. | core::steps::tests::e27_t06_c2_the_question_for_an_unknown_program_names_the_error_of_the_configuration<br>hook_lift::e27_t06_c2_the_question_for_an_unknown_program_names_the_error_of_the_configuration | green |
| E27-T06-C3 | In the log and in the proof of `epic verify`, the setup has the line `setup passed` or `setup failed`, as every check has; a copy that is set up already says `setup not run: the copy is as it was`. | epic_close::e27_t06_c3_a_proof_with_the_setup_row_is_accepted_shown_and_closed<br>epic_verify::e27_t06_c3_the_setup_has_its_line_in_the_log_and_its_row_in_the_proof | green |
| E27-T06-C4 | The demo of `epic accept` has `setup: <command>` as its step after `git switch`, before the build, and the other steps are numbered after it; without `setup:` it is as before. | epic_accept::e27_t06_c4_the_demo_that_accept_shows_has_the_setup_before_the_build<br>epic_verify::e27_t06_c4_the_demo_has_the_setup_as_its_step_before_the_build | green |
| E27-T07-C1 [epic] | A project made only of shell scripts (check commands, `setup:`, `run:`, a line for each test) goes through `epic start --approved`, a task with a red test, `task verify`, `epic verify` with an `[epic]` criterion proven by the lines of `functional`, and `epic accept`, and the commands of its checks run through the hook without a question. | not_rust::e27_t07_c1_a_project_of_shell_scripts_goes_through_the_whole_flow | green |
| E27-T07-C2 [manual] | In the container of the field test, G05, G06, G07, G09 and G10 are tried again with a Node project, and the result of each is written into the field test note; the log is shown to the developer. |  | yes |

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

1. `git switch epic/E27-any-language`; the code has the fingerprint 7222528824e2767d87b2bc8dcbfbd774b3fb5f13.
2. Build it: `cargo build --release`
3. Run the whole suite: `sh scripts/test-lines.sh`

What was tried, for each criterion that shows the epic as a whole:

- E27-T07-C1 [epic]: A project made only of shell scripts (check commands, `setup:`, `run:`, a line for each test) goes through `epic start --approved`, a task with a red test, `task verify`, `epic verify` with an `[epic]` criterion proven by the lines of `functional`, and `epic accept`, and the commands of its checks run through the hook without a question.: green
  - `not_rust::e27_t07_c1_a_project_of_shell_scripts_goes_through_the_whole_flow`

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
- coverage of the changed code: the command passed with a threshold of 80% and 49 changed files

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-29.

Accepted code: 7222528824e2767d87b2bc8dcbfbd774b3fb5f13
