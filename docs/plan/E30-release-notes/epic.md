# E30 release-notes

Status: accepted (2026-12-31)

Issue: github#452

Goal: The notes of release 0.3.1 say what E25 to E28 changed, by finding of `docs/brainstorm/2026-12-28-field-test.md`.

Out of scope: code; E29

## Epic criteria

- E30-C1 [manual]: The notes of release 0.3.1 say that the release path works without a way out by hand: the agent can run `release start` and `fix finish`, `setup:` runs in a copy outside the project, a release fix and a hotfix can be approved, the packages are the ones the developer saw, and existing notes are named, not an error (findings G15, G17 to G21, G23, G24, G30, G31; E25).
- E30-C2 [manual]: The notes say what a first day needs: branch names from task names, the tracker in `init`, a missing workflow named by `setup check`, and `raise_version:` (G01, G03, G13, G14; E26).
- E30-C3 [manual]: The notes say that the reports of all kinds of tests prove criteria, that `run:` takes a list, and that the messages name the wrong line of `config.yml` and of `setup:` (G05, G06, G07, G09, G10; E27).
- E30-C4 [manual]: The notes say that each approval is asked once, that `kit/` merges and code on `docs/` branches are stopped, that checks that do nothing are refused, and that the criteria of the epic are checked, proven and locked (G04, G16, G27, G29, G32, G33; E28).

## Decisions

- The notes are the criteria of this epic, because devflow writes the notes of a release from its closed epics; E25 to E28 stay in release 0.4.0 and are not repeated there.
- The criteria are manual: no test can say that a sentence is true of the code of four other epics, and the tests of those epics prove the code.
- The findings G02, G08, G11, G12, G22, G25, G26 and G28 are E29 and are not claimed.

## Change log
