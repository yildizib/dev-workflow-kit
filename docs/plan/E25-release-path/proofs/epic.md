# E25 release-path: proof

Written by `devflow epic verify` on 2026-12-29. It is never edited by hand.

Fingerprint: 870663f9a34438df01413088d623cc5d32b353a9

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E25-T01-C1 | After a release whose merge commit on `main` is not in `develop`, `epic start --approved` on a new hotfix records the approval as the first commit of the branch. | fix::e25_t01_c1_a_hotfix_after_a_release_of_devflow_is_approved | green |
| E25-T01-C2 | On a release fix it does the same, while the release branch holds the commit with the release notes. | fix::e25_t01_c2_a_release_fix_is_approved_on_top_of_the_release_notes | green |
| E25-T01-C3 | A branch with a commit of its own is still refused, and the message names the base of this branch (`main`, `release/<version>` or `develop`) in its `git reset --soft`. | core::epic::tests::e25_t01_c3_every_kind_of_epic_has_its_own_base<br>fix::e25_t01_c3_a_branch_with_a_commit_of_its_own_is_refused_with_its_own_base | green |
| E25-T01-C4 | `epic review` on a fix epic names the changes since its own base, not since `develop`. | fix::e25_t01_c4_the_review_of_a_fix_names_the_changes_since_its_own_base | green |
| E25-T02-C1 | `release start` with the mark of an agent and its tag cuts the branch and commits the notes, without a secret review before it. | release::e25_t02_c1_an_agent_cuts_a_release_without_a_secret_review | green |
| E25-T02-C2 | A secret in the text of the notes still stops the commit, and the branch and the file are taken back. | release::e25_t02_c2_a_secret_in_the_notes_stops_the_release_and_leaves_nothing | green |
| E25-T02-C3 | A commit of an agent that devflow did not make is still refused without the review. | release::e25_t02_c3_another_commit_of_an_agent_still_needs_the_review | green |
| E25-T02-C4 | When `docs/releases/<version>.md` is in `develop` already, `release start` stops before it cuts the branch, says that devflow writes this file and names what to do with it. | release::e25_t02_c4_notes_that_are_there_already_stop_before_the_branch | green |
| E25-T03-C1 | `release verify` and the full QA of `fix ship` run `setup:` before the checks every time, and a setup that fails makes the QA red. | fix::e25_t03_c1_c3_the_full_qa_and_the_merge_of_a_hotfix_are_set_up_first<br>release::e25_t03_c1_release_verify_runs_the_setup_every_time | green |
| E25-T03-C2 | `epic verify` runs `setup:` again when the content of its copy changed since the last run, and not when it is the same. | epic_verify::e25_t03_c2_the_setup_runs_again_only_when_the_copy_changed | green |
| E25-T03-C3 | The copies in which packages are built, and those in which `release finish` and `fix finish` try the merge, run `setup:` first. | release::e25_t03_c3_a_setup_that_fails_builds_no_package<br>release::e25_t03_c3_packages_and_the_merge_of_a_release_are_set_up_first | green |
| E25-T03-C4 | The workflow of the GitHub adapter runs `setup:` before the build, and the file in this repository is equal to it. | release::e25_t03_c4_the_workflow_runs_the_setup_before_the_build | green |
| E25-T04-C1 | Every copy lies outside the folder of the project, in a place of its own for each project and each worktree. | adapters::git::copies::tests::e25_t04_c1_each_project_and_each_worktree_has_a_place_of_its_own<br>hook_checks::e25_t04_c1_a_project_and_its_worktree_do_not_share_a_copy<br>release::e25_t04_c1_a_copy_lies_outside_the_project_and_is_used_again | green |
| E25-T04-C2 | In a project whose check needs an installed package that `setup:` does not install, `release verify` and `epic verify` are red, although the working copy has the package. | epic_verify::e25_t04_c2_epic_verify_finds_no_package_of_the_working_copy<br>release::e25_t04_c2_release_verify_finds_no_package_of_the_working_copy | green |
| E25-T04-C3 | The copies of an older devflow in the git folder are removed, and git lists no worktree for them any more. | release::e25_t04_c3_the_copies_of_an_older_devflow_are_removed_and_its_records_stay | green |
| E25-T04-C4 | A decision record names the place, why it was chosen, and what stays behind when a project is deleted. | release::e25_t04_c4_a_decision_record_names_the_place_of_the_copies | green |
| E25-T05-C1 | The workflow starts by hand or by `release ship` only; a pushed tag does not start it. | adapters::github::tests::e25_t05_c1_only_a_start_by_hand_or_by_the_ship_starts_the_workflow | green |
| E25-T05-C2 | With the answer `here`, `release ship` starts no run, and the files of the release are the ones it built. | release::e25_t05_c2_packages_built_here_are_the_ones_of_the_release | green |
| E25-T05-C3 | With the answer `host`, `release ship` starts the run and waits for the run it started, not for an older one of the same tag. | adapters::github::tests::e25_t05_c3_the_run_that_was_started_is_the_one_newer_than_all_before<br>release::e25_t05_c3_an_older_run_of_the_same_tag_does_not_count | green |
| E25-T05-C4 | After a failed run the same command starts a new one, and no second tag or release is made. | release::e25_t05_c4_after_a_failed_run_the_same_command_starts_a_new_one | green |
| E25-T05-C5 | `migrate kit` renews a workflow file that an older devflow wrote, and leaves one that the developer changed as it is and names it. | migrate_kit::e25_t05_c5_the_workflow_of_an_older_devflow_is_renewed_and_a_changed_one_is_named | green |
| E25-T06-C1 | `fix start --release` writes one task that lists every failure of the full QA. | fix::e25_t06_c1_a_release_fix_begins_with_one_task_for_every_failure | green |
| E25-T06-C2 | Its message says that the criterion must name the cause and needs a test or `[manual]`, and that the task is split when the failures have more than one cause. | fix::e25_t06_c2_a_release_fix_says_that_its_criterion_names_the_cause | green |
| E25-T06-C3 | After the approval of a fix epic the next step is the red test and `fix verify`, not `task start`. | fix::e25_t06_c3_the_approval_of_a_fix_names_the_red_test_and_fix_verify | green |
| E25-T06-C4 | `fix ship` of a release fix pushes the release branch when the host does not have it yet, instead of naming `release ship`. | fix::e25_t06_c4_the_ship_of_a_release_fix_pushes_a_release_branch_that_the_host_lacks | green |
| E25-T06-C5 | `sync status` names an open fix epic, and the full QA of a hotfix names `fix ship` as the next step. | fix::e25_t06_c5_the_full_qa_of_a_hotfix_names_fix_ship<br>sync_differences::e25_t06_c5_an_open_fix_epic_is_named_beside_an_open_epic_and_without_one | green |
| E25-T07-C1 | In a terminal, `yes` and `here` that were typed while the full QA ran do not answer the questions of `fix ship`; the command waits for a new answer. | typed_ahead::e25_t07_c1_what_is_typed_during_the_full_qa_answers_nothing_of_fix_ship | green |
| E25-T07-C2 | The same holds for every other question in which the developer decides: `release ship`, `epic accept`, `task finish` and `rights`. | typed_ahead::e25_t07_c2_every_other_question_of_the_developer_waits_for_a_new_answer | green |
| E25-T07-C3 | The terminal is in its old state after the question, also when the command is stopped with Ctrl-C. | typed_ahead::e25_t07_c3_the_terminal_is_as_before_after_an_answer_and_after_ctrl_c | green |
| E25-T08-C1 [manual] | In the container a release, a release fix and a hotfix with an open epic beside it go from start to end without a git command by hand; the log is shown to the developer. |  | yes |
| E25-T08-C2 [manual] | G15, G17, G18, G19, G20, G21, G23, G24, G30 and G31 are tried again there, and the result of each is written into the field test note. |  | yes |
| E25-T09-C1 | When an earlier run of the host for the tag still builds, `release ship` with `here` uploads nothing and names the run and the two ways on: wait until it ends, or cancel it on the host. | release::e25_t09_c1_packages_from_here_wait_until_the_run_on_the_host_has_ended | green |
| E25-T10-C1 | In a test project without a name for commits, git refuses a commit on macOS as it does on Linux, so a test that lacks the name fails on both. | repository::e25_t10_c1_a_test_project_without_a_name_for_commits_cannot_commit | green |
| E25-T10-C2 | When a killed run left a half-written file of devflow behind, the next `epic verify` runs to its end and writes the proof. | epic_verify::e25_t10_c2_what_a_killed_run_left_half_written_does_not_stop_the_next_one | green |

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

1. `git switch epic/E25-release-path`; the code has the fingerprint 870663f9a34438df01413088d623cc5d32b353a9.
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
- coverage of the changed code: the tests reach 5690 of 6571 lines of the changed code, and the threshold is 80%

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-29.

Accepted code: 870663f9a34438df01413088d623cc5d32b353a9
