# E26 first-day: proof

Written by `devflow epic verify` on 2026-12-29. It is never edited by hand.

Fingerprint: 21b153947395d3f8f7f9b4c916222e9fa2af17ee

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E26-T01-C1 | `## T02 Card registration` starts on the branch `feature/E03-T02-card-registration`: lower case, and one `-` for everything between that is no letter and no digit. | formats::terms::tests::e26_t01_c1_everything_between_letters_and_digits_becomes_one_dash<br>task_start::e26_t01_c1_a_name_as_people_write_it_gives_a_branch | green |
| E26-T01-C2 | `epic check` refuses a name that has no letter and no digit, with its line, so `task start` never fails on the name of a branch. | epic::e26_t01_c2_a_name_that_gives_no_branch_is_refused | green |
| E26-T01-C3 | A task that is open already keeps the branch that its status line names, and every command finds it there. | task_clean::e26_t01_c3_the_cleanup_finds_the_branch_of_the_status_line<br>task_start::e26_t01_c3_an_open_task_keeps_the_branch_of_its_status_line | green |
| E26-T02-C1 | `init --tracker github` writes `trackers: github` and the release workflow in the same commit as the rest; a name that devflow does not know is refused with the known names, and nothing is written. | init_host::e26_t02_c1_an_unknown_tracker_is_refused_and_nothing_is_written<br>init_host::e26_t02_c1_the_named_tracker_is_in_the_first_commit<br>init_host::e26_t02_c1_a_project_with_commits_gets_the_tracker_and_keeps_its_own_workflow | green |
| E26-T02-C2 | Without the option `init` asks for the tracker in a terminal; an empty answer, or no terminal, writes what `init` writes today. | init_host::e26_t02_c2_without_a_terminal_nothing_is_asked<br>init_host::e26_t02_c2_a_terminal_is_asked_for_the_tracker | green |
| E26-T02-C3 | While the project has no code, a commit that changes only `.devflow/config.yml` beside documents needs no check command; the secret scanner still reads it. | init_host::e26_t02_c3_the_secret_scanner_and_the_reader_still_see_the_settings<br>init_host::e26_t02_c3_the_settings_of_a_project_without_code_need_no_check_command | green |
| E26-T02-C4 | When the project has code, the same commit is refused without the check commands, as today. | core::checks::tests::e26_t02_c4_settings_and_pages_are_no_code_of_the_project<br>init_host::e26_t02_c4_with_code_the_settings_need_the_check_commands | green |
| E26-T03-C1 | `setup check` names a missing release workflow when `trackers:` names a host that has one, and names the command that writes it; its exit does not change. | setup::e26_t03_c1_a_missing_workflow_of_the_host_is_named_and_changes_no_exit | green |
| E26-T03-C2 | The named command writes the workflow also when the kit of the project is current. | migrate_kit::e26_t03_c2_the_workflow_is_written_also_when_the_kit_is_current | green |
| E26-T03-C3 | A project without such a host is told nothing about it. | setup::e26_t03_c3_without_a_host_nothing_is_said_about_its_files | green |
| E26-T04-C1 | `raise_version:` is read from `.devflow/config.yml`; a command without `{version}` is refused with its line. | formats::config::tests::e26_t04_c1_the_command_that_raises_the_version_is_read_and_names_the_number | green |
| E26-T04-C2 | `release start` runs it on the release branch with the number of the release, commits what it changed in a commit of its own, and then compares the version that the project reports. | release::e26_t04_c2_a_command_that_changed_nothing_is_not_called_a_raise<br>release::e26_t04_c2_a_version_that_develop_has_already_is_not_raised_again<br>release::e26_t04_c2_an_agent_gives_its_tag_to_both_commits<br>release::e26_t04_c2_start_raises_the_version_on_the_release_branch_in_a_commit_of_its_own | green |
| E26-T04-C3 | When the command fails, or the project reports another number after it, `release start` says so and takes back the branch and every change. | core::version::tests::e26_t04_c3_a_failed_command_is_told_with_its_end_and_its_last_lines<br>release::e26_t04_c3_a_commit_that_a_hook_stops_is_named_with_its_reason<br>release::e26_t04_c3_a_command_that_fails_or_misses_the_number_leaves_nothing_behind | green |
| E26-T04-C4 | With `raise_version:`, `release check` does not ask that `develop` has the number already; without it, both commands work as today. | release::e26_t04_c4_check_does_not_ask_that_develop_has_the_number_when_start_raises_it | green |
| E26-T04-C5 | A change of `raise_version:` by an agent is always asked to the developer. | core::edits::tests::e26_t04_c5_every_change_of_the_command_that_raises_the_version_is_asked | green |
| E26-T05-C1 | After the commit of the approved plan of a hotfix, `epic start --approved` runs `raise_version:` with the next patch number and commits what it changed in a commit of its own. | fix::e26_t05_c1_both_commits_name_the_model_when_one_is_given<br>fix::e26_t05_c1_the_approval_of_a_hotfix_raises_the_version_in_a_commit_of_its_own | green |
| E26-T05-C2 | When the command fails, the approval stays, its changes are taken back, and the message says how to go on. | core::version::tests::e26_t05_c2_the_message_says_what_stays_and_how_to_go_on<br>fix::e26_t05_c2_a_command_that_fails_leaves_the_approval_and_takes_its_changes_back<br>fix::e26_t05_c2_a_wrong_number_leaves_the_approval_and_takes_its_changes_back<br>fix::e26_t05_c2_new_files_and_folders_of_a_failed_command_are_gone | green |
| E26-T05-C3 | A release fix and a normal epic run no such command, and without the setting a hotfix works as today. | fix::e26_t05_c3_a_normal_epic_runs_no_command<br>fix::e26_t05_c3_a_hotfix_without_the_setting_works_as_before_also_with_a_broken_version<br>fix::e26_t05_c3_a_release_fix_runs_no_command | green |
| E26-T05-C4 [epic] | A project made with `init --tracker github` goes to a verified release and a verified hotfix, and the version is raised by devflow in both. | first_day::e26_t05_c4_a_project_from_init_goes_to_a_verified_release_and_a_verified_hotfix | green |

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

1. `git switch epic/E26-first-day`; the code has the fingerprint 21b153947395d3f8f7f9b4c916222e9fa2af17ee.
2. Build it: `cargo build --release`
3. Run the whole suite: `cargo test`

What was tried, for each criterion that shows the epic as a whole:

- E26-T05-C4 [epic]: A project made with `init --tracker github` goes to a verified release and a verified hotfix, and the version is raised by devflow in both.: green
  - `first_day::e26_t05_c4_a_project_from_init_goes_to_a_verified_release_and_a_verified_hotfix`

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
- coverage of the changed code: the tests reach 5075 of 5382 lines of the changed code, and the threshold is 80%

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-29.

Accepted code: 21b153947395d3f8f7f9b4c916222e9fa2af17ee
