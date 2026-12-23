# E24 debts

Status: accepted (2026-12-23)

Issue: github#331

Goal: The debts of earlier releases that need no new design are paid, and the records of debts that are already paid are closed.

Out of scope: debts that only a real run against GitHub can pay; signing the packages; a musl build; publishing pages; moving `release verify` into the background

## Epic criteria

- A command of an agent that sets `DEVFLOW_COMMIT` is blocked, so an agent cannot pass for devflow in the rule of the release branch.
- The kit names no agent tool in `.gitignore`: each adapter gives the ignored files of its tool, and the block is the sum of the adapters.
- The git hook reads the model that was recorded for the session, and refuses an agent commit whose tag does not fit it; without a record the commit goes on as before.
- The release notes list the release-fix epics of the release.
- `install.sh` without a version takes the newest release that has a package for the platform; the page on `gh-pages` changes only with the approval of the developer.
- Every debt that this epic pays is marked paid in `docs/plan/debts.md` with what proves it, and the two records that were already paid are closed.

## Decisions

- Only debts that need no new design are in this epic. What only a real run against GitHub can show, and what is a design of its own (signing, musl, pages, a background `release verify`), stays a debt.
- `migrate all --apply` keeps asking on standard input. A flag that answers for the developer would let an agent give the approval.
- The model record is read in a soft way first: no record, no refusal. The hard rule of decision record 0007 comes when every adapter has proven that it records the model, because OpenCode and Codex may not give it, and the agent would then be refused for no fault of its own.
- The file of `install.sh` on `gh-pages` is the developer's decision, by a pull request from a `pages/` branch.

## Change log

- 2026-12-23: T05: The developer approved the new text of E24-T05-C2: the install page fetches install.sh from main, so nothing goes to gh-pages.
