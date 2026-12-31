# E31 raise-version: proof

Written by `devflow epic verify` on 2026-12-31. It is never edited by hand.

Fingerprint: 92d722a16096cb5288f55dcca5b546e57c90fb6f

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E31-T01-C1 | `scripts/raise-version.sh <number>` run on a copy of `Cargo.toml`, `Cargo.lock` and `.devflow/version` writes the number in each, and every other line stays as it was. | raise_version::e31_t01_c1_the_script_writes_the_number_in_each_place_and_nothing_else | green |
| E31-T01-C2 | The script stops with an error and changes no file when the number is not three numbers (`1.2`, `v1.2.3`, `1.2.3-rc1`) or is missing. | raise_version::e31_t01_c2_the_script_refuses_a_number_that_is_not_three_numbers | green |
| E31-T01-C3 | `.devflow/config.yml` has `raise_version: sh scripts/raise-version.sh {version}`. | raise_version::e31_t01_c3_the_configuration_names_the_script | green |
| E31-C1 [epic] | The command of `raise_version:` in the configuration of this project, run with a number on a copy of the project, makes `Cargo.toml`, `Cargo.lock` and `.devflow/version` carry that number, and the command of `version:` then prints it. | raise_version::e31_c1_the_command_of_raise_version_makes_the_project_report_the_number | green |
| E31-C2 [manual] | `release start 0.3.1` raises the version of this project by itself, in one commit on the release branch, and the project then reports 0.3.1. | answer of the developer on 2026-12-31 | yes |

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

1. `git switch epic/E31-raise-version`; the code has the fingerprint 92d722a16096cb5288f55dcca5b546e57c90fb6f.
2. Build it: `cargo build --release`
3. Run the whole suite: `sh scripts/test-lines.sh`

What was tried, for each criterion that shows the epic as a whole:

- E31-C1 [epic]: The command of `raise_version:` in the configuration of this project, run with a number on a copy of the project, makes `Cargo.toml`, `Cargo.lock` and `.devflow/version` carry that number, and the command of `version:` then prints it.: green
  - `raise_version::e31_c1_the_command_of_raise_version_makes_the_project_report_the_number`
- E31-C2 [manual]: `release start 0.3.1` raises the version of this project by itself, in one commit on the release branch, and the project then reports 0.3.1.: open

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
- coverage of the changed code: the command passed with a threshold of 80% and 4 changed files

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-31.

Accepted code: 92d722a16096cb5288f55dcca5b546e57c90fb6f
