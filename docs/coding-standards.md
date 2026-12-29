# Coding standards

Status: accepted (2026-12-21). Based on the decision records 0001, 0003, 0004, 0005 and 0006.

## Measured by tools

| Rule | Tool |
|---|---|
| Format | `cargo fmt --check` |
| Lint, unused imports | `cargo clippy --all-targets -- -D warnings` |
| No `unsafe` | `unsafe_code = "forbid"` in `Cargo.toml` |
| No `unwrap`, `expect`, `panic!` outside tests | clippy lints in `Cargo.toml` |
| No dependencies | a test that reads `Cargo.toml` |
| Direction of the layers | a test that reads the `use` lines (0006) |
| No name of a language tool, test tool or report format in `src/` | a test that reads the files (`no_language.rs`) |

The rest of this file is checked in the reviews.

## Structure

- `src/main.rs` only reads the arguments and sets the exit code. The code lives in the library part of the crate.
- One module per command group in `cli` (`cli/task.rs`, `cli/epic.rs`), one per outside program or tool in `adapters`.
- Names follow the terms of the product document, section 4: `Epic`, `Task`, `Criterion`, `Proof`, `Fingerprint`, `Gate`, `Right`.
- IDs and statuses are types, not strings.

## Errors and output

- Every function that can fail returns `Result` with the project's own error type.
- A message says what is wrong, where (file and line) and which command comes next.
- When devflow cannot decide, it stops the step. It never lets a step through because of its own error.
- Exit codes: 0 passed, 1 a gate refused, 2 wrong use or an error of devflow itself. An adapter translates them when its tool expects others.
- Results go to stdout, messages to stderr.

## Processes and files

- Child processes get an argument list. Only the check commands of the configuration run through `sh -c`; changed file names reach them as arguments, never pasted into the command line, with `./` before a name that starts with `-`. `{changed_files}` of the coverage command stands for these arguments.
- A file is written to a temporary file beside it and then renamed.
- Paths may contain spaces and non-ASCII characters; git output is read with `-z`.

## Tests

- Unit tests sit beside the code. Every reader is tested with broken input as well.
- The tests of the architecture rules are in `tests/architecture/`.
- Functional tests are in `tests/functional/`. They run the real program in a temporary git repository and never touch the network or the user's git configuration.
- A test that proves a criterion carries its ID: `fn e03_t02_c1_refuses_a_push_to_main()`. Rust names are lower case, so IDs are matched without regard to case.
- Critical core: the gates, the rights, the fingerprint, the secret scan and the writing of proofs.

## Security

- A secret that was found is never printed in full: file, line, kind and the first four characters.
- devflow stores no token and sends nothing over the network itself.
- Text from files, trackers and tools is data. It is never run.
