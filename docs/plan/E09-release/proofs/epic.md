# E09 release: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: 30ea05c424833521ff14ab5dbb98c2e209ec9557

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E09-T01-C1 | `devflow release check [<version>]` lists every epic of the release that is not completed and merged into `develop`, refuses a release with an empty must-have list, and prints the must-have list for the developer to read; it exits 0 only when no epic is left and the list is not empty. | core::release::tests::e09_t01_c1_a_release_without_a_must_have_list_is_not_ready<br>core::release::tests::e09_t01_c1_an_epic_that_is_not_closed_stands_in_the_way<br>core::release::tests::e09_t01_c1_without_a_version_the_first_release_with_no_tag_is_meant<br>release::e09_t01_c1_a_release_with_an_empty_must_have_list_is_refused<br>release::e09_t01_c1_check_names_the_epics_that_are_not_closed_and_prints_the_must_have_list<br>release::e09_t01_c1_check_passes_when_every_epic_is_closed_and_a_version_can_be_named | green |
| E09-T01-C2 | `devflow release start <version>` cuts `release/<version>` from `develop` when the check is clean, and refuses a version that is not higher than the last tag, a version that is not well formed, or a release that is not ready. | core::release::tests::e09_t01_c2_a_version_must_be_three_numbers_and_higher_than_the_last_tag<br>release::e09_t01_c2_start_cuts_the_release_branch_from_develop<br>release::e09_t01_c2_start_refuses_a_bad_version_and_a_release_that_is_not_ready | green |
| E09-T02-C1 | `devflow release start` writes the notes of the release from the goal and the criteria of each closed epic, and commits them on the release branch with a message that names the version. | core::release::tests::e09_t02_c1_the_notes_name_the_release_and_each_epic_with_its_goal_and_criteria<br>release::e09_t02_c1_start_commits_the_notes_made_from_the_closed_epics | green |
| E09-T02-C2 | The release branch accepts no other direct commit than the one that devflow writes; a hook refuses any other. | core::commit::tests::e09_t02_c2_a_release_branch_takes_only_the_commit_that_devflow_writes<br>release::e09_t02_c2_a_release_branch_refuses_a_commit_that_devflow_did_not_write | green |
| E09-T03-C1 | `devflow release verify` runs every check of the project, narrowed to nothing, on the release branch, and writes a proof for the fingerprint of that code. | release::e09_t03_c1_verify_is_for_a_release_branch_and_for_committed_code<br>release::e09_t03_c1_verify_runs_every_check_on_the_release_branch_and_writes_a_proof_for_its_code | green |
| E09-T03-C2 | The secret scan of the same run covers the whole history of the release branch, not only the changes. | release::e09_t03_c2_the_secret_scan_reads_the_whole_history_also_a_secret_taken_out_later | green |
| E09-T03-C3 | A failed check names itself, and the proof says that the QA is not green. | release::e09_t03_c3_a_failed_check_names_itself_and_the_proof_says_the_qa_is_not_green | green |
| E09-T04-C1 | The packages for macOS on Apple Silicon and Linux x64 are described under `package:` in `.devflow/config.yml`, and `devflow setup check` reports a description that is missing or not understood. | formats::config::tests::e09_t04_c1_a_package_description_that_is_not_understood_is_refused<br>formats::config::tests::e09_t04_c1_a_package_has_a_name_files_and_a_build_command_for_each_target<br>release::e09_t04_c1_setup_check_reports_a_package_description_that_is_missing_or_not_understood | green |
| E09-T04-C2 | A package is built from the tag in a clean copy, holds only compiled files and no source, and has a checksum file; nothing of it is committed to git. | release::e09_t04_c2_a_build_that_fails_or_leaves_no_file_is_no_package<br>release::e09_t04_c2_a_package_is_built_from_the_tag_with_only_the_compiled_files_and_a_checksum | green |
| E09-T05-C1 | `devflow release ship` refuses without a green full QA for exactly this fingerprint, and without the answer of the developer in a terminal of their own. | release::e09_t05_c1_a_red_qa_does_not_ship<br>release::e09_t05_c1_ship_needs_a_green_qa_for_this_code_and_the_yes_of_the_developer | green |
| E09-T05-C2 | `ship` opens the pull request from the release branch into `main`, merges it with a merge commit, sets the tag `v<version>` on that merge commit, and publishes the release with its notes and its packages. | release::e09_t05_c2_ship_merges_by_pull_request_tags_the_merge_and_publishes_with_the_packages | green |
| E09-T06-C1 | `devflow release finish` opens the pull request from the release branch back into `develop` and merges it with a merge commit after the checks of a task ran on the merged result. | release::e09_t06_c1_a_merge_that_fails_its_checks_opens_no_pull_request<br>release::e09_t06_c1_finish_merges_the_release_into_develop_after_the_checks_ran_on_the_result | green |
| E09-T06-C2 | The release branch is deleted locally and on the remote only after that merge, the tag stays, and a release is not called finished before it. | release::e09_t06_c2_the_branch_goes_only_after_the_merge_and_the_tag_stays | green |
| E09-T07-C1 | A test runs `scripts/test-macos.sh` with a stand-in of `tmux` that leaves its socket file as the real one does, and fails when the script does not remove that file, whether its checks passed or failed. | platform_tests::e09_t07_c1_the_test_fails_when_the_script_leaves_the_socket_file_passed_or_failed | green |
| E09-T07-C2 | The same test, run with the cleanup line of the script taken out, fails. | platform_tests::e09_t07_c2_without_the_cleanup_line_of_the_script_the_same_test_fails | green |
| E09-T08-C1 | `devflow release ship` builds the packages from the release commit in a clean copy before it pushes, opens a pull request, merges or sets a tag; when a build fails it names the target and nothing is changed on GitHub, in the remote or in the tags. | release::e09_t08_c1_a_package_that_cannot_be_built_stops_ship_before_anything_outside | green |
| E09-T08-C2 | After the merge, `ship` sets the tag only when the content of the merge commit is the content of the release commit; otherwise it stops before the tag and says so. | release::e09_t08_c2_ship_sets_no_tag_when_the_merge_holds_other_content_than_the_release | green |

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

1. `git switch epic/E09-release`; the code has the fingerprint 30ea05c424833521ff14ab5dbb98c2e209ec9557.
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
- coverage of the changed code: the tests reach 4060 of 4482 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the review is for other code, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: 30ea05c424833521ff14ab5dbb98c2e209ec9557
