# E23 remote-packages: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: 78b8e6d08496c1a2e234149452dd108bf5284f72

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E23-T01-C1 | With a host that answers, `epic close` pushes the branch, opens the pull request into `develop` and merges it, which a test shows with a stand-in `gh` and its log of calls. | epic_close::e23_t01_c1_a_host_that_answers_gets_the_pull_request_and_the_merge | green |
| E23-T01-C2 | With a host that is named but does not answer, `epic close` merges on this machine, says that it did, and names as its next step a pull request from a branch that holds the merge commit, not a push to `develop`. | epic_close::e23_t01_c2_a_host_that_does_not_answer_gives_a_merge_here_and_a_pull_request_as_next_step | green |
| E23-T02-C1 | The contract has the operations start a run for a tag, wait for it (success, failure, or no run found within the time) and list the files of the release of a tag, and a host that fills only the issues does not have to fill them. | core::forge::tests::e23_t02_c1_the_runs_are_operations_that_a_host_without_runs_need_not_fill | green |
| E23-T02-C2 | The GitHub adapter does them with `gh workflow run`, `gh run list`, `gh run watch` and `gh release view`, which tests show with a stand-in `gh`: success, a failed run, no run and a release without files. | adapters::github::tests::e23_t02_c2_a_good_run_passes_and_a_failed_one_says_how_it_ended<br>adapters::github::tests::e23_t02_c2_no_run_and_a_run_that_does_not_end_are_told_apart<br>adapters::github::tests::e23_t02_c2_the_files_of_a_release_are_listed_and_a_release_that_is_not_there_is_none | green |
| E23-T02-C3 | The local adapter refuses them, and the rules of the steps of an agent give the same answers as before for the commands of runs and releases. | host_steps::e23_t02_c3_looking_at_runs_and_releases_needs_no_right_and_starting_a_run_is_asked | green |
| E23-T03-C1 | The contract lets an adapter give files that its host needs in the project, and `init` and `migrate kit` write them for the host that `trackers:` names, without overwriting a file that the developer changed. | migrate_kit::e23_t03_c1_the_workflow_is_written_for_a_named_host_and_a_changed_one_is_left | green |
| E23-T03-C2 | The workflow of the GitHub adapter starts on a tag and by hand with the tag as input, builds each target of the package setting in a clean checkout of the tag on a runner of its platform, and attaches the archive and its checksum file under the names of `release package`; a test reads the generated file for each of these parts. | adapters::github::tests::e23_t03_c2_the_workflow_builds_each_target_and_attaches_the_package_under_its_name | green |
| E23-T03-C3 | This repository has the workflow file, equal to what the adapter writes. | adapters::github::tests::e23_t03_c3_this_repository_holds_the_workflow_that_the_adapter_writes | green |
| E23-T04-C1 | A functional test runs `release ship` with the answers on standard input and a stand-in `gh`, and shows that a project that reports another version than the release is refused before anything is asked of the host. | release::e23_t04_c1_ship_refuses_a_wrong_version_before_the_host | green |
| E23-T04-C2 | The same for `fix ship`. | fix::e23_t04_c2_fix_ship_refuses_a_wrong_version_before_the_host_and_says_which | green |
| E23-T04-C3 | With the right version both commands go on to the question of the developer, and a test shows that an agent still cannot answer it. | fix::e23_t04_c3_fix_ship_with_the_right_version_asks_the_developer_and_an_agent_cannot_answer<br>release::e23_t04_c3_ship_with_the_right_version_asks_the_developer_and_an_agent_cannot_answer | green |
| E23-T05-C1 | After the yes of the developer, `release ship` asks whether the packages are built here or on the host; the host is offered only when the adapter has a workflow and the project is connected. | cli::release::ship::tests::e23_t05_c1_the_host_is_offered_only_when_its_adapter_has_a_workflow<br>release::e23_t05_c1_after_the_yes_ship_asks_where_the_packages_are_built | green |
| E23-T05-C2 | When they are built here, the packages exist before the tag is pushed, so a package that cannot be built leaves no tag on the remote; a test shows it with a target whose build fails. | release::e23_t05_c2_a_package_that_fails_when_it_is_built_leaves_no_tag_on_the_remote | green |
| E23-T05-C3 | A release that the host already has for the tag is not published again: the same command skips that step and goes on, which a test shows with a stand-in `gh`. | release::e23_t05_c3_a_release_that_the_host_has_is_not_published_again | green |
| E23-T06-C1 | With the host chosen, after the tag is pushed `release ship` starts or finds the run of the tag and waits for it, and it stops with the reason when the run fails or none starts. | release::e23_t06_c1_the_run_is_found_or_started_and_waited_for_and_a_failed_or_missing_one_stops | green |
| E23-T06-C2 | After a good run it checks that the release has the archive and the checksum file of every target of the package setting, and it stops naming what is missing; only then it says that the release is shipped. | release::e23_t06_c2_a_release_with_a_package_missing_is_not_shipped | green |
| E23-T06-C3 | A stopped ship leaves the tag and the merge as they are, and the same command goes on from the run without a second tag or a second release. | release::e23_t06_c3_a_stopped_ship_goes_on_from_the_run_without_a_second_tag_or_release | green |
| E23-T06-C4 | `fix ship` takes the same two ways to the packages, because it uses the same step. | fix::e23_t06_c4_fix_ship_takes_the_same_two_ways_to_the_packages | green |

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

1. `git switch epic/E23-remote-packages`; the code has the fingerprint 78b8e6d08496c1a2e234149452dd108bf5284f72.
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
- coverage of the changed code: the tests reach 2176 of 2600 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: 78b8e6d08496c1a2e234149452dd108bf5284f72
