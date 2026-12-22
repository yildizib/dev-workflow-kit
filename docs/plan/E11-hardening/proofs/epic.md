# E11 hardening: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: a42878a1a3e4a9e042c6c2939292ae5644a28ae5

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E11-T01-C1 | `scripts/github-proof.sh <owner/repo>` runs the steps of `task finish`, `epic close` and `epic cancel` that write to GitHub (open and merge a pull request with a merge commit, close an issue as not planned) in the given repository, and prints what each step did. | github_proof::e11_t01_c1_a_step_that_github_answers_wrongly_stops_the_script<br>github_proof::e11_t01_c1_the_script_runs_the_write_commands_with_the_arguments_of_devflow | green |
| E11-T01-C2 | The script refuses the repository this project pushes to, and a repository that is not private. | github_proof::e11_t01_c2_the_script_refuses_a_repository_it_cannot_read_and_a_wrong_name<br>github_proof::e11_t01_c2_the_script_refuses_a_repository_that_is_not_private<br>github_proof::e11_t01_c2_the_script_refuses_the_repository_the_project_pushes_to | green |
| E11-T01-C3 [manual] | The developer ran it against a throwaway private repository and every step worked; a difference that was found is corrected or written into `docs/plan/debts.md`. |  | yes |
| E11-T02-C1 | `devflow epic cancel --approved "<reason>"` makes a `docs/` branch from `develop` that carries the plan folder and the change of `plan.md`, and says which branch it made. | epic_cancel::e11_t02_c1_a_cancel_with_changes_that_are_not_committed_is_refused<br>epic_cancel::e11_t02_c1_the_cancel_carries_the_plan_folder_to_a_docs_branch_made_from_develop | green |
| E11-T02-C2 | It deletes the epic branch and the branches of its finished tasks, here and on the remote, only after the `docs/` branch is made; a branch with unmerged commits is kept and named. | epic_cancel::e11_t02_c2_nothing_is_deleted_before_the_docs_branch_is_made<br>epic_cancel::e11_t02_c2_a_task_branch_with_commits_that_are_not_merged_is_kept_and_named<br>epic_cancel::e11_t02_c2_the_epic_branch_and_the_merged_task_branches_are_deleted_here_and_on_the_remote | green |
| E11-T02-C3 | A failing step changes nothing, and the same command goes on. | epic_cancel::e11_t02_c3_a_stopped_commit_changes_nothing_and_the_same_command_goes_on | green |
| E11-T03-C1 | `devflow epic verify` starts the medium QA on the frozen copy in the background and returns at once; a second start while one runs is refused. | epic_verify::e11_t03_c1_the_verify_starts_in_the_background_and_a_second_start_is_refused | green |
| E11-T03-C2 | `devflow status` says that the run is going on, and shows the result when it is done. | epic_verify::e11_t03_c2_the_status_says_that_the_run_goes_on_and_shows_the_result | green |
| E11-T03-C3 | A run that stops half way writes no green proof, and the next `epic verify` starts anew. | epic_verify::e11_t03_c3_a_run_that_is_killed_writes_no_proof_and_the_next_one_starts_anew | green |
| E11-T04-C1 | `scripts/test-macos.sh` runs every check command in a new tmux session with its own temporary home and git configuration, and ends the session. | platform_tests::e11_t04_c1_the_macos_script_runs_every_check_in_its_own_tmux_session_and_home | green |
| E11-T04-C2 | `scripts/test-linux.sh` runs the same in a Docker container from a copy of the source, and leaves nothing behind. | platform_tests::e11_t04_c2_the_linux_script_gives_a_copy_to_a_container_and_leaves_nothing_behind | green |
| E11-T04-C3 | Both scripts exit non-zero when a check fails, and name it. | platform_tests::e11_t04_c3_both_scripts_exit_with_an_error_and_name_the_checks_that_failed | green |
| E11-T04-C4 [manual] | The developer saw both scripts green on the final code of the epic. |  | yes |
| E11-T05-C1 | `.devflow/config.yml` has `trackers: github`, and `devflow setup check` and `devflow sync status` show GitHub as connected. | trackers_on::e11_t05_c1_the_configuration_of_this_project_names_github | green |
| E11-T05-C2 | The three debts of E08 are removed from `docs/plan/debts.md`. | trackers_on::e11_t05_c2_the_debts_of_e08_are_paid_and_removed | green |
| E11-T06-C1 | The check commands that a run of `epic verify` starts, and the tests they run, do not see the variable that marks the run. | setup::e11_t06_c1_a_check_does_not_see_the_mark_of_a_background_run | green |
| E11-T06-C2 [epic] | Every functional test is green when it runs inside a run of `epic verify`, on the frozen copy, so that `epic verify` of a test project is a call of its own and not the run of the outer one. | epic_verify::e11_t06_c2_an_epic_verify_inside_a_run_of_epic_verify_is_a_call_of_its_own | green |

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

1. `git switch epic/E11-hardening`; the code has the fingerprint a42878a1a3e4a9e042c6c2939292ae5644a28ae5.
2. Build it: `cargo build --release`
3. Run the whole suite: `cargo test`

What was tried, for each criterion that shows the epic as a whole:

- E11-T06-C2 [epic]: Every functional test is green when it runs inside a run of `epic verify`, on the frozen copy, so that `epic verify` of a test project is a call of its own and not the run of the outer one.: green
  - `epic_verify::e11_t06_c2_an_epic_verify_inside_a_run_of_epic_verify_is_a_call_of_its_own`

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
- coverage of the changed code: the tests reach 838 of 935 lines of the changed code, and the threshold is 80%

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: a42878a1a3e4a9e042c6c2939292ae5644a28ae5
