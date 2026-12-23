# E22 forge-core: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: 30d4635cfbea7b23825ce09f94ce5d29f556b1e2

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E22-T01-C1 | The contract in `src/core` has two parts: the tracker (open an issue, close it as done or as not planned, read its state) and the code host (find, open, squash and merge a pull request, read its state and base, publish a release). It also has the connection, with the three answers local, offline (with its reason) and connected (with the name of the repository), and the name that devflow shows for the host. | core::forge::tests::e22_t01_c1_a_host_that_is_none_of_the_real_ones_fills_the_contract<br>core::forge::tests::e22_t01_c1_the_tracker_alone_can_be_filled_without_a_code_host | green |
| E22-T01-C2 | Every public function of `src/adapters/github.rs` maps to one operation of the contract, and none is left without one. | adapters::forges::tests::e22_t01_c2_every_public_function_of_the_github_adapter_maps_to_one_operation | green |
| E22-T01-C3 | The registry in `src/adapters` gives the adapter that `trackers:` names, and the local adapter when none is named; a name that is not in it is refused with the names that exist. A test adapter in the core proves the contract. | adapters::forges::tests::e22_t01_c3_a_name_that_is_not_in_the_registry_is_refused_with_the_names_that_exist<br>adapters::forges::tests::e22_t01_c3_the_tracker_of_the_config_names_the_adapter_and_none_names_local | green |
| E22-T02-C1 | The GitHub adapter fills the contract with the same `gh` calls; the tests of `src/adapters/github.rs` pass with the same expectations. | adapters::github::tests::e22_t02_c1_github_is_found_by_its_name_and_asks_nothing_of_gh_without_a_remote | green |
| E22-T02-C2 | The answers of `gh` (missing, not logged in, not reached) and the messages that name GitHub and `https://cli.github.com` live in the adapter; `src/core/connection.rs` names no host. | adapters::github::tests::e22_t02_c2_the_words_of_gh_are_worded_by_the_adapter<br>core::connection::tests::e22_t02_c2_a_project_without_a_remote_says_so_without_a_host<br>core::connection::tests::e22_t02_c2_the_words_about_the_host_are_the_ones_that_the_adapter_gave | green |
| E22-T03-C1 | The local adapter answers `local` for the connection and does nothing on a host; its tests show it. | adapters::local::tests::e22_t03_c1_the_local_adapter_answers_local_and_does_nothing_on_a_host | green |
| E22-T03-C2 | One function of the core makes the merge on this machine and gives the record `local (<commit>)` for the answer local and `pending (local <commit>)` for the answer offline; a unit test covers both. | core::connection::tests::e22_t03_c2_a_merge_on_this_machine_is_local_without_a_tracker_and_pending_with_one | green |
| E22-T04-C1 | `task finish`, `task issue`, `epic close`, `epic issue` and `epic cancel` call no `github::` function and take the adapter from the registry; a local or offline merge goes through the one path of T03. | core::forge::tests::e22_t04_c1_a_reference_names_the_host_and_is_read_only_by_that_host<br>forge_callers::e22_t04_c1_the_commands_of_tasks_and_epics_call_no_function_of_a_host | green |
| E22-T04-C2 | Their functional tests pass with the same expectations, including the texts that name GitHub. | adapters::forges::tests::e22_t04_c2_what_is_pending_waits_for_the_host_of_the_project_or_the_first_host<br>task_issue::e22_t04_c2_a_pending_issue_names_the_host_it_waits_for_with_or_without_a_tracker | green |
| E22-T05-C1 | `sync`, `sync push`, `release ship`, `release finish`, `fix ship`, `fix finish`, `init` and the pre-tool-use hook call no `github::` function. | adapters::forges::tests::e22_t05_c1_sync_release_fix_init_and_the_hook_call_no_function_of_a_host | green |
| E22-T05-C2 | The reference `github#41` in a plan is read with the name of the adapter, and no plan file changes; the tests of these commands pass with the same expectations. | core::sync::tests::e22_t05_c2_a_reference_is_read_with_the_name_of_the_host_of_the_project | green |
| E22-T06-C1 | The GitHub adapter names its program `gh` and says which of its commands only read, which write, which merge into a permanent branch and which can write anything; `src/core/steps.rs` names no host program. | adapters::github::tests::e22_t06_c1_the_adapter_names_its_program_and_says_what_each_command_does<br>adapters::forges::tests::e22_t06_c1_the_rules_of_the_steps_name_no_program_of_a_host | green |
| E22-T06-C2 | Every test of today for the steps of `gh` passes with the same expectation (allow, ask or block, with its reason). | host_steps::e22_t06_c2_a_release_is_the_developers_and_a_merge_into_a_permanent_branch_too<br>host_steps::e22_t06_c2_a_right_belongs_to_the_kind_of_step_of_the_host_program | green |
| E22-T07-C1 | A test fails when a file under `src/core` or `src/cli` calls `github::` or names `github`, `GitHub` or `gh`, except on an allowlist in the test that gives a reason for each entry (`gh-pages`; the files of the old kit in `migrate`). | forge_callers::e22_t07_c1_a_test_finds_the_name_of_a_host_where_the_allowlist_does_not_let_it_pass | green |
| E22-T07-C2 | The address of the releases of devflow itself (`src/core/update.rs`) lives in the adapter that fetches them. | forge_contract::e22_t07_c2_the_address_of_the_releases_of_devflow_is_the_adapters | green |
| E22-T07-C3 | One contract test runs against every registered adapter, and a guide says what a new host adds: an adapter, a line in the registry and a name for `trackers:`. | forge_contract::e22_t07_c3_every_registered_adapter_keeps_the_contract<br>forge_contract::e22_t07_c3_the_guide_names_what_a_new_host_adds_and_every_method_of_the_contract | green |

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

1. `git switch epic/E22-forge-core`; the code has the fingerprint 30d4635cfbea7b23825ce09f94ce5d29f556b1e2.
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
- coverage of the changed code: the tests reach 5250 of 5999 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: 30d4635cfbea7b23825ce09f94ce5d29f556b1e2
