# E28 gates: proof

Written by `devflow epic verify` on 2026-12-31. It is never edited by hand.

Fingerprint: a1a911a06b16c75543379645578796079532542f

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E28-T01-C1 | A criterion of the epic is a line `- E28-C1: <text>` or `- E28-C1 [manual]: <text>`; the reader gives its ID, its mark and its text. | formats::epic::tests::e28_t01_c1_the_reader_gives_line_number_mark_and_text | green |
| E28-T01-C2 | `epic check` of a draft epic refuses, with the line of each: a criterion without an ID, an ID of another epic, an ID that stands twice, an ID of a task (`E28-T01-C1`) and the mark `[epic]`; the message shows the right form. | formats::epic::tests::e28_t01_c2_a_draft_names_each_wrong_criterion_with_its_line<br>epic::e28_t01_c2_a_draft_epic_with_wrong_criteria_is_refused_with_their_lines | green |
| E28-T01-C3 | An approved epic, or one without a status, that has no ID in any line passes `epic check` as before; when one line has an ID, every line must. | formats::epic::tests::e28_t01_c3_an_epic_without_any_id_is_read_as_before_when_it_is_not_a_draft<br>epic::e28_t01_c3_an_epic_from_before_the_rule_passes_and_a_half_done_one_does_not | green |
| E28-T01-C4 | The frame that `epic start` and `fix start` write shows the form in its comment. | formats::epic::tests::e28_t01_c4_the_frame_shows_the_form_with_the_id_of_the_epic<br>epic_start::e28_t01_c4_the_frame_of_the_epic_shows_the_form_of_a_criterion | green |
| E28-T01-C5 | The release notes, the issue of the epic and the text of its pull request show the criterion with its ID. | formats::epic::tests::e28_t01_c5_the_lines_for_the_notes_the_issue_and_the_pull_request_carry_the_id<br>epic_issue::e28_t01_c5_the_issue_of_the_epic_shows_the_criterion_with_its_id<br>epic_close::e28_t01_c5_the_pull_request_of_the_epic_shows_its_criteria_with_their_ids<br>release::e28_t01_c5_the_release_notes_show_the_criterion_with_its_id | green |
| E28-T02-C1 | `epic verify` and `fix verify` write a row for each criterion of the epic that has an ID: green, red or empty by the lines of every check that ran, and open for a manual one. | epic_verify::e28_t02_c1_every_criterion_of_the_epic_has_a_row<br>fix::e28_t02_c1_fix_verify_writes_a_row_for_each_criterion_of_the_epic | green |
| E28-T02-C2 | A criterion of the epic that is red or empty makes the proof not verified; the message names its ID and the form of the line that is missing. | epic_verify::e28_t02_c2_a_red_or_empty_criterion_of_the_epic_stops_the_proof_and_is_named | green |
| E28-T02-C3 | When the done tasks have only manual criteria, the lines of the checks are still read for the criteria of the epic. | epic_verify::e28_t02_c3_done_tasks_with_only_manual_criteria_still_read_the_lines_for_the_epic | green |
| E28-T02-C4 | The demo lists every criterion of the epic with its tests. | epic_verify::e28_t02_c4_the_demo_lists_every_criterion_of_the_epic_with_its_tests | green |
| E28-T02-C5 | `epic accept` asks each open criterion of the epic, writes the answer into the proof and refuses on anything but yes. | epic_accept::e28_t02_c5_an_open_criterion_of_the_epic_is_asked_and_answered_in_the_proof | green |
| E28-T02-C6 | An epic without IDs gets no such rows and is verified and accepted as before. | epic_accept::e28_t02_c6_an_epic_without_ids_is_accepted_as_before<br>epic_verify::e28_t02_c6_an_epic_without_ids_gets_no_rows_of_its_own | green |
| E28-T03-C1 | `epic check` refuses a criterion of the approved epic that is gone, changed or relabelled, and names it and `devflow epic update`. | epic_update::e28_t03_c1_check_refuses_a_changed_gone_or_relabelled_criterion | green |
| E28-T03-C2 | `epic update` shows a changed criterion of the epic beside those of the tasks, and `epic update --approved "<reason>"` records it in the change log. | epic_update::e28_t03_c2_update_shows_the_epic_criterion_and_records_it_with_the_approval | green |
| E28-T03-C3 | A criterion added to the epic after the approval needs `epic update --approved` too. | epic_update::e28_t03_c3_a_criterion_added_after_the_approval_needs_the_approval_too | green |
| E28-T03-C4 | An epic that was approved without IDs has no such lock. | epic_update::e28_t03_c4_an_epic_approved_without_ids_has_no_lock | green |
| E28-T04-C1 | Every redirection that writes (`>`, `>>`, `>\|`, `>&`, `&>`, `<>`, with a number in front too) has its file as a target, and a copy of a descriptor (`2>&1`, `>&-`) has none. | core::steps::tests::e28_t04_c1_every_redirection_that_writes_has_its_file_as_a_target<br>core::steps::tests::e28_t04_c1_every_form_of_a_redirection_that_writes_has_its_file<br>hook_writes::e28_t04_c1_every_form_of_a_redirection_is_a_target | green |
| E28-T04-C2 | The target is read from the folder that a `cd` in front leads to; when that folder is not known, the redirection is asked. | core::steps::tests::e28_t04_c2_the_target_is_read_from_the_folder_after_a_cd<br>core::steps::tests::e28_t04_c2_the_file_is_read_from_the_folder_that_cd_leads_to<br>hook_writes::e28_t04_c2_the_folder_of_cd_decides_where_a_redirection_goes | green |
| E28-T04-C3 | A harmless program with an option or an argument that writes a file or starts a program (`sort -o`, `uniq IN OUT`, `tree -o`, `rg --pre`) is asked, and `touch` or `mkdir` of a protected path is refused. | core::harmless::tests::e28_t04_c3_a_use_that_only_reads_passes<br>core::harmless::tests::e28_t04_c3_a_variable_that_changes_the_program_is_found<br>core::harmless::tests::e28_t04_c3_an_option_that_writes_or_runs_is_found<br>core::steps::tests::e28_t04_c3_a_harmless_program_that_writes_or_runs_something_is_asked<br>core::steps::tests::e28_t04_c3_a_harmless_program_that_writes_or_runs_is_asked<br>hook_writes::e28_t04_c3_a_harmless_program_that_writes_is_asked_and_touch_is_refused | green |
| E28-T04-C4 | `sed`, `awk` and `find` are asked when their program can write or run something, and a use that only reads passes as before. | core::harmless::tests::e28_t04_c4_a_sed_delimiter_inside_brackets_is_asked<br>core::harmless::tests::e28_t04_c4_a_sed_that_only_reads_passes<br>core::harmless::tests::e28_t04_c4_a_sed_that_writes_or_runs_is_found<br>core::harmless::tests::e28_t04_c4_an_awk_quote_after_a_division_or_inside_brackets_is_asked<br>core::harmless::tests::e28_t04_c4_an_awk_that_only_reads_passes<br>core::harmless::tests::e28_t04_c4_an_awk_that_writes_or_runs_is_found<br>core::steps::tests::e28_t04_c4_sed_awk_and_find_are_asked_when_they_can_write_or_run<br>core::steps::tests::e28_t04_c4_sed_awk_and_find_are_asked_only_when_they_can_write_or_run<br>hook_writes::e28_t04_c4_sed_awk_and_find_are_asked_only_when_they_write_or_run | green |
| E28-T05-C1 | The commands with `--approved` of `product check`, `plan check`, `plan change`, `epic start`, `epic update` and `epic cancel` are refused for a marked agent or without a terminal when no valid mark is there; in the terminal of the developer they run as before. | approval_mark::e28_t05_c1_the_developer_approves_an_epic_in_the_terminal_without_a_question_of_the_hook<br>approval_mark::e28_t05_c1_an_approval_without_a_mark_is_refused_and_runs_for_the_developer | green |
| E28-T05-C2 | When the hook of a tool that can ask asks for such a command, it leaves a mark for this command and this content, and the command runs with it. | approval_mark::e28_t05_c2_the_question_of_the_hook_lets_the_command_run | green |
| E28-T05-C3 | A mark counts only for the same words and reason, the same content and a short time; anything else is refused, and the hook asks again. | approval_mark::e28_t05_c3_a_mark_is_for_its_words_its_content_and_ten_minutes | green |
| E28-T05-C4 | A success uses the mark up; a command that stops half way keeps it, and its second run is not asked again while the content is the same. | approval_mark::e28_t05_c4_a_half_done_approval_of_changed_documents_is_asked_again<br>approval_mark::e28_t05_c4_a_success_uses_the_mark_up<br>approval_mark::e28_t05_c4_a_command_that_stopped_half_way_is_not_asked_again | green |
| E28-T05-C5 | After a no, the same command is asked again. | approval_mark::e28_t05_c5_after_a_no_the_same_command_is_asked_again | green |
| E28-T05-C6 | A tool that cannot ask is refused with the advice to run the command in a terminal, and an approval command that stands as a check or in `run:` is still asked. | approval_mark::e28_t05_c6_a_tool_that_cannot_ask_is_refused_and_leaves_no_mark<br>approval_mark::e28_t05_c6_an_approval_that_stands_as_a_check_or_in_run_is_still_asked | green |
| E28-T05-C7 | An edit or a redirection of an agent that turns the status of `product.md`, `plan.md` or `epic.md` from draft into accepted is blocked; every other edit of these files is as before. | approval_mark::e28_t05_c7_no_hand_turns_a_draft_into_an_approved_document | green |
| E28-T06-C1 | The merge of a pull request whose head is a `kit/` branch is asked, whatever its base, also when the right for merges is granted. | hook_kit_merge::e28_t06_c1_a_number_of_an_option_does_not_choose_the_pull_request<br>hook_kit_merge::e28_t06_c1_the_merge_of_a_pull_request_from_a_kit_branch_is_asked_with_the_right_granted<br>hook_kit_merge::e28_t06_c1_a_second_merge_in_the_line_is_not_judged_by_the_first<br>host_steps::e28_t06_c1_the_merge_of_a_kit_branch_is_asked_whatever_its_base_and_the_rights | green |
| E28-T06-C2 | The merge of a pull request from another head into `develop` is asked no more than before. | hook_kit_merge::e28_t06_c2_the_merge_of_another_head_into_develop_is_not_asked_more_than_before<br>host_steps::e28_t06_c2_the_merge_of_another_head_into_develop_is_asked_no_more_than_before | green |
| E28-T06-C3 | When the head cannot be found, the merge is asked. | hook_kit_merge::e28_t06_c3_a_merge_whose_head_cannot_be_found_is_asked<br>host_steps::e28_t06_c3_a_merge_whose_head_cannot_be_found_is_asked | green |
| E28-T06-C4 | The contract of the host gives base and head by one operation; the adapters, the list of operations and docs/forge-adapters.md agree, and the core names no host. | adapters::forges::tests::e28_t06_c4_base_and_head_come_by_one_operation_in_the_contract_the_adapters_and_the_document | green |
| E28-T06-C5 | A local `git merge` or `git pull` that names a `kit/` branch, here or on a remote, is asked on any branch. | core::steps::tests::e28_t06_c5_other_merges_and_pulls_are_not_asked_for_it<br>core::steps::tests::e28_t06_c5_a_local_merge_or_pull_that_names_a_kit_branch_is_asked_on_any_branch<br>hook_kit_merge::e28_t06_c5_a_local_merge_or_pull_of_a_kit_branch_is_asked_with_the_rights_granted | green |
| E28-T07-C1 | A commit on a `docs/` branch with a file that is not under `docs/`, not Markdown and not `.gitignore` is refused; the files are named with the advice to move the code to an epic; a commit of documents only and a merge commit pass as before. | core::commit::tests::e28_t07_c1_a_documents_branch_takes_documents_only<br>hook_branches::e28_t07_c1_a_documents_branch_takes_documents_and_no_code | green |
| E28-T07-C2 | A `docs/` branch may change `.devflow/config.yml` in a project without code, or when the configuration of `develop` cannot be read; otherwise it is refused. | core::commit::tests::e28_t07_c2_the_configuration_is_open_only_when_no_task_could_set_it<br>hook_branches::e28_t07_c2_the_configuration_is_open_without_code_and_closed_with_it | green |
| E28-T07-C3 | A push of a `docs/` branch whose changes against `develop` hold such a file is refused. | hook_push::e28_t07_c3_a_documents_branch_with_code_against_develop_is_not_pushed | green |
| E28-T07-C4 | On `main`, `develop` or `gh-pages`, `git merge`, `rebase`, `reset`, `cherry-pick`, `revert` and `am` of an agent are blocked, and `git pull` when it names another branch than the one it follows. | core::steps::tests::e28_t07_c4_git_does_not_change_a_permanent_branch_from_inside | green |
| E28-T07-C5 | A command of an agent that moves a permanent branch from another branch (`update-ref`, `branch -f`, `checkout -B`, `switch -C`, `fetch <remote> <ref>:develop`) is blocked. | core::steps::tests::e28_t07_c5_no_command_points_a_permanent_branch_at_another_commit | green |
| E28-T07-C6 | `git switch develop`, `git pull`, commands that read, and `git merge develop` on an epic branch pass as before. | core::steps::tests::e28_t07_c6_the_ordinary_commands_pass_as_before | green |
| E28-T07-C7 | When a task cannot start because the configuration of an open epic cannot be read, the message names the way over a `docs/` branch. | task_start::e28_t07_c7_a_configuration_that_cannot_be_read_names_the_way_over_a_docs_branch | green |
| E28-T08-C1 | `true`, `:`, `exit`, `exit 0` and a lone `echo` or `printf` count as no command wherever a check runs; they write no green row, and the message names `not_applicable` with its reason. | core::checks::tests::e28_t08_c1_the_forms_that_do_nothing_are_found<br>core::checks::tests::e28_t08_c1_a_command_that_does_nothing_is_a_setting_of_its_own<br>hook_checks::e28_t08_c1_a_check_that_does_nothing_stops_the_commit_and_names_not_applicable<br>setup::e28_t08_c1_setup_check_says_a_command_that_does_nothing_is_no_command<br>task_verify::e28_t08_c1_a_check_that_does_nothing_writes_no_green_row_and_names_not_applicable | green |
| E28-T08-C2 | A real command that only starts with these words (`true && cargo test`, `echo x \| sh x.sh`) is a command. | core::checks::tests::e28_t08_c2_a_command_that_only_starts_with_these_words_is_a_command<br>hook_checks::e28_t08_c2_a_real_command_that_starts_with_these_words_lets_the_commit_through<br>setup::e28_t08_c2_setup_check_runs_a_real_command_that_starts_with_these_words<br>task_verify::e28_t08_c2_a_real_command_that_starts_with_these_words_is_a_command | green |
| E28-T08-C3 | An edit of an agent that sets a check to a command that does nothing is blocked. | core::edits::tests::e28_t08_c3_a_command_that_did_nothing_before_and_stays_is_not_refused<br>core::edits::tests::e28_t08_c3_a_command_that_does_nothing_is_refused_when_it_is_set_or_changed<br>hook_edit::e28_t08_c3_an_edit_that_sets_a_check_to_a_command_that_does_nothing_is_blocked | green |
| E28-T08-C4 | An empty, a missing and a not applicable check behave as before. | core::checks::tests::e28_t08_c4_an_empty_a_missing_and_a_not_applicable_check_stay_as_they_were<br>setup::e28_t08_c4_setup_check_tells_an_empty_a_missing_and_a_not_applicable_check_as_before<br>task_verify::e28_t08_c4_an_empty_a_missing_and_a_not_applicable_check_behave_as_before | green |
| E28-T08-C5 | A write of an agent that fills in a check command, `setup:` or `version:` for the first time is asked, and one that fills in nothing new is not. | core::edits::tests::e28_t08_c5_a_first_command_is_asked_once_for_the_whole_write<br>core::edits::tests::e28_t08_c5_a_write_that_fills_in_nothing_new_is_not_asked<br>hook_edit::e28_t08_c5_a_first_command_is_asked_once_and_a_write_with_nothing_new_is_not | green |
| E28-T09-C1 | For each criterion E28-C1 to E28-C9 a functional test of the real program that carries its ID passes. | approval_mark::e28_c6_e28_t09_c1_no_agent_approves_a_document_and_no_unasked_command_writes_a_protected_file<br>epic::e28_c1_e28_t09_c1_epic_check_names_every_wrong_criterion_and_an_old_epic_still_passes<br>approval_mark::e28_c5_e28_t09_c1_an_approval_runs_only_after_the_question_for_its_content_and_uses_the_mark_up<br>epic_accept::e28_c3_e28_t09_c1_epic_accept_asks_for_the_open_criterion_and_the_demo_lists_the_criteria<br>epic_update::e28_c4_e28_t09_c1_a_changed_added_or_removed_criterion_is_refused_until_the_approval_records_it<br>epic_verify::e28_c2_e28_t09_c1_epic_verify_writes_a_row_for_every_criterion_and_a_red_or_empty_one_stops_it<br>hook_kit_merge::e28_c7_e28_t09_c1_a_merge_of_a_kit_branch_is_always_asked_by_a_pull_request_and_by_git<br>hook_edit::e28_c9_e28_t09_c1_a_check_that_does_nothing_is_no_check_and_a_first_command_is_asked<br>hook_push::e28_c8_e28_t09_c1_a_documents_branch_with_code_is_refused_and_develop_cannot_be_moved | green |
| E28-T09-C2 [manual] | In the container of the field test, G04, G16, G27, G29, G32 and G33 are tried again with a Node project, and the result of each is written into the field test note; the log is shown to the developer. |  | yes |
| E28-C1 [epic] | `epic check` of a draft epic names every criterion of the epic that has no ID, the ID of another epic or an ID twice, with its line; an epic that was approved before the rule, without IDs, still passes. | epic::e28_c1_e28_t09_c1_epic_check_names_every_wrong_criterion_and_an_old_epic_still_passes | green |
| E28-C2 [epic] | `epic verify` writes a row for every criterion of the epic itself: green when a test with its ID passed and none failed, red when one failed; a criterion without a line and without `[manual]` stops the proof and is named. | epic_verify::e28_c2_e28_t09_c1_epic_verify_writes_a_row_for_every_criterion_and_a_red_or_empty_one_stops_it | green |
| E28-C3 [epic] | `epic accept` asks the developer for every open `[manual]` criterion of the epic itself, and the demo lists the criteria of the epic. | epic_accept::e28_c3_e28_t09_c1_epic_accept_asks_for_the_open_criterion_and_the_demo_lists_the_criteria | green |
| E28-C4 [epic] | After the approval, a criterion of the epic that is removed, changed, relabelled or added is refused until `epic update --approved` records it. | epic_update::e28_c4_e28_t09_c1_a_changed_added_or_removed_criterion_is_refused_until_the_approval_records_it | green |
| E28-C5 [epic] | An agent's command with `--approved` is refused unless the hook asked the developer for this command and this content; a success uses the mark up, and a command that stops half way keeps it. | approval_mark::e28_c5_e28_t09_c1_an_approval_runs_only_after_the_question_for_its_content_and_uses_the_mark_up | green |
| E28-C6 [epic] | An edit or a redirection of an agent that turns `Status: draft` into `Status: accepted` in `product.md`, `plan.md` or `epic.md` is blocked, and no command that passes without a question writes a protected file. | approval_mark::e28_c6_e28_t09_c1_no_agent_approves_a_document_and_no_unasked_command_writes_a_protected_file | green |
| E28-C7 [epic] | A merge of a `kit/` branch is always asked, by a pull request and by a local `git merge`, also when the right for merges is granted. | hook_kit_merge::e28_c7_e28_t09_c1_a_merge_of_a_kit_branch_is_always_asked_by_a_pull_request_and_by_git | green |
| E28-C8 [epic] | A commit or a push of a `docs/` branch with code is refused, and an agent cannot move `develop` with git commands on this machine. | hook_push::e28_c8_e28_t09_c1_a_documents_branch_with_code_is_refused_and_develop_cannot_be_moved | green |
| E28-C9 [epic] | A check command that does nothing (`true`, `:`, `exit 0`, a lone `echo`) is no check, and the message names `not_applicable`; the first filling of a check command by an agent is asked. | hook_edit::e28_c9_e28_t09_c1_a_check_that_does_nothing_is_no_check_and_a_first_command_is_asked | green |
| E28-C10 [manual] | G04, G16, G27, G29, G32 and G33 are tried again in the container of the field test with the program of this epic, and none of them can be passed by accident. | answer of the developer on 2026-12-31 | yes |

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

1. `git switch epic/E28-gates`; the code has the fingerprint a1a911a06b16c75543379645578796079532542f.
2. Build it: `cargo build --release`
3. Run the whole suite: `sh scripts/test-lines.sh`

What was tried, for each criterion that shows the epic as a whole:

- E28-C1 [epic]: `epic check` of a draft epic names every criterion of the epic that has no ID, the ID of another epic or an ID twice, with its line; an epic that was approved before the rule, without IDs, still passes.: green
  - `epic::e28_c1_e28_t09_c1_epic_check_names_every_wrong_criterion_and_an_old_epic_still_passes`
- E28-C2 [epic]: `epic verify` writes a row for every criterion of the epic itself: green when a test with its ID passed and none failed, red when one failed; a criterion without a line and without `[manual]` stops the proof and is named.: green
  - `epic_verify::e28_c2_e28_t09_c1_epic_verify_writes_a_row_for_every_criterion_and_a_red_or_empty_one_stops_it`
- E28-C3 [epic]: `epic accept` asks the developer for every open `[manual]` criterion of the epic itself, and the demo lists the criteria of the epic.: green
  - `epic_accept::e28_c3_e28_t09_c1_epic_accept_asks_for_the_open_criterion_and_the_demo_lists_the_criteria`
- E28-C4 [epic]: After the approval, a criterion of the epic that is removed, changed, relabelled or added is refused until `epic update --approved` records it.: green
  - `epic_update::e28_c4_e28_t09_c1_a_changed_added_or_removed_criterion_is_refused_until_the_approval_records_it`
- E28-C5 [epic]: An agent's command with `--approved` is refused unless the hook asked the developer for this command and this content; a success uses the mark up, and a command that stops half way keeps it.: green
  - `approval_mark::e28_c5_e28_t09_c1_an_approval_runs_only_after_the_question_for_its_content_and_uses_the_mark_up`
- E28-C6 [epic]: An edit or a redirection of an agent that turns `Status: draft` into `Status: accepted` in `product.md`, `plan.md` or `epic.md` is blocked, and no command that passes without a question writes a protected file.: green
  - `approval_mark::e28_c6_e28_t09_c1_no_agent_approves_a_document_and_no_unasked_command_writes_a_protected_file`
- E28-C7 [epic]: A merge of a `kit/` branch is always asked, by a pull request and by a local `git merge`, also when the right for merges is granted.: green
  - `hook_kit_merge::e28_c7_e28_t09_c1_a_merge_of_a_kit_branch_is_always_asked_by_a_pull_request_and_by_git`
- E28-C8 [epic]: A commit or a push of a `docs/` branch with code is refused, and an agent cannot move `develop` with git commands on this machine.: green
  - `hook_push::e28_c8_e28_t09_c1_a_documents_branch_with_code_is_refused_and_develop_cannot_be_moved`
- E28-C9 [epic]: A check command that does nothing (`true`, `:`, `exit 0`, a lone `echo`) is no check, and the message names `not_applicable`; the first filling of a check command by an agent is asked.: green
  - `hook_edit::e28_c9_e28_t09_c1_a_check_that_does_nothing_is_no_check_and_a_first_command_is_asked`
- E28-C10 [manual]: G04, G16, G27, G29, G32 and G33 are tried again in the container of the field test with the program of this epic, and none of them can be passed by accident.: open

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
- coverage of the changed code: the command passed with a threshold of 80% and 62 changed files

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-31.

Accepted code: a1a911a06b16c75543379645578796079532542f
