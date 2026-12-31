# E30 release-notes: proof

Written by `devflow epic verify` on 2026-12-31. It is never edited by hand.

Fingerprint: a1a911a06b16c75543379645578796079532542f

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E30-T01-C1 [manual] | The developer has read the notes that `release start 0.3.1` writes and finds each of the four criteria of the epic true. |  | yes |
| E30-C1 [manual] | The notes of release 0.3.1 say that the release path works without a way out by hand: the agent can run `release start` and `fix finish`, `setup:` runs in a copy outside the project, a release fix and a hotfix can be approved, the packages are the ones the developer saw, and existing notes are named, not an error (findings G15, G17 to G21, G23, G24, G30, G31; E25). | answer of the developer on 2026-12-31 | yes |
| E30-C2 [manual] | The notes say what a first day needs: branch names from task names, the tracker in `init`, a missing workflow named by `setup check`, and `raise_version:` (G01, G03, G13, G14; E26). | answer of the developer on 2026-12-31 | yes |
| E30-C3 [manual] | The notes say that the reports of all kinds of tests prove criteria, that `run:` takes a list, and that the messages name the wrong line of `config.yml` and of `setup:` (G05, G06, G07, G09, G10; E27). | answer of the developer on 2026-12-31 | yes |
| E30-C4 [manual] | The notes say that each approval is asked once, that `kit/` merges and code on `docs/` branches are stopped, that checks that do nothing are refused, and that the criteria of the epic are checked, proven and locked (G04, G16, G27, G29, G32, G33; E28). | answer of the developer on 2026-12-31 | yes |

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

1. `git switch epic/E30-release-notes`; the code has the fingerprint a1a911a06b16c75543379645578796079532542f.
2. Build it: `cargo build --release`
3. Run the whole suite: `sh scripts/test-lines.sh`

What was tried, for each criterion that shows the epic as a whole:

- E30-C1 [manual]: The notes of release 0.3.1 say that the release path works without a way out by hand: the agent can run `release start` and `fix finish`, `setup:` runs in a copy outside the project, a release fix and a hotfix can be approved, the packages are the ones the developer saw, and existing notes are named, not an error (findings G15, G17 to G21, G23, G24, G30, G31; E25).: open
- E30-C2 [manual]: The notes say what a first day needs: branch names from task names, the tracker in `init`, a missing workflow named by `setup check`, and `raise_version:` (G01, G03, G13, G14; E26).: open
- E30-C3 [manual]: The notes say that the reports of all kinds of tests prove criteria, that `run:` takes a list, and that the messages name the wrong line of `config.yml` and of `setup:` (G05, G06, G07, G09, G10; E27).: open
- E30-C4 [manual]: The notes say that each approval is asked once, that `kit/` merges and code on `docs/` branches are stopped, that checks that do nothing are refused, and that the criteria of the epic are checked, proven and locked (G04, G16, G27, G29, G32, G33; E28).: open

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
- coverage of the changed code: the command passed with a threshold of 80% and 0 changed files

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-31.

Accepted code: a1a911a06b16c75543379645578796079532542f
