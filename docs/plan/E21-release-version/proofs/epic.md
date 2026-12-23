# E21 release-version: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: a5f4b3577ddccf7eb0198ad7195a696c577a1044

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E21-T01-C1 | `.devflow/config.yml` takes `version: <command>`; a file without the key is read as before, and the key with no command, or with a second line under it, is refused with its line number. | formats::config::tests::e21_t01_c1_the_command_of_the_version_is_read_and_a_wrong_one_is_refused | green |
| E21-T01-C2 | The version of the project is what the command prints, without surrounding white space, run in a clean copy of the commit that is meant; a command that fails or prints nothing is an error that names the command and what it said. | core::version::tests::e21_t01_c2_a_command_that_printed_nothing_says_so<br>release::e21_t01_c2_a_version_command_that_fails_names_itself | green |
| E21-T01-C3 | `release check` and `release start` stop when the version of `develop` is not the number of the release, say both numbers and the setting, and make no branch; `release verify` and `release ship` stop again on the release branch before anything is pushed. | core::version::tests::e21_t01_c3_the_message_names_both_numbers_the_place_and_the_setting<br>release::e21_t01_c3_check_and_start_stop_when_develop_reports_another_version_and_cut_no_branch<br>release::e21_t01_c3_verify_and_ship_stop_on_the_release_branch_before_anything_is_pushed | green |
| E21-T01-C4 | `fix verify` and `fix ship` stop on a difference between the version of the fix branch and the number of the hotfix; `fix start` does not check. | fix::e21_t01_c4_fix_verify_stops_on_a_hotfix_version_that_is_not_the_next_patch | green |
| E21-T01-C5 | Without the setting these commands go on, and each says that the version was not checked and names the setting. | core::version::tests::e21_t01_c5_the_note_names_the_setting<br>release::e21_t01_c5_without_the_setting_the_commands_go_on_and_say_nothing_was_compared | green |
| E21-T02-C1 | `Cargo.toml` and `Cargo.lock` say 0.3.0, `devflow --version` prints it, and `.devflow/config.yml` has the `version:` command that prints 0.3.0. | own_kit::e21_t02_c1_this_repository_reports_one_version_in_every_place | green |
| E21-T02-C2 | `.devflow/version` is written from the kit, the test that compares the kit of this repository with the one that `init` writes passes, and the copy in `.devflow/bin` is renewed, so the git hooks run 0.3.0. | own_kit::e21_t02_c2_the_version_file_is_the_one_of_the_kit | green |
| E21-T02-C3 [manual] | The developer approves the new `version:` line in `.devflow/config.yml`, which is part of the fingerprint. |  | yes |
| E21-T03-C1 | The product document names the setting in section 13, the commands and the place of each check in 6.10 and 6.11, and says that a hotfix raises its own version; `docs/commands.md` lists the setting and the messages. | own_kit::e21_t03_c1_the_documents_name_the_setting_and_the_places_of_the_check | green |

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

1. `git switch epic/E21-release-version`; the code has the fingerprint a5f4b3577ddccf7eb0198ad7195a696c577a1044.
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
- coverage of the changed code: the tests reach 1170 of 1318 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: a5f4b3577ddccf7eb0198ad7195a696c577a1044
