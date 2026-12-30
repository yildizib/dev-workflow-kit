# E28 gates: tasks

## T01 epic-criteria-ids
status: completed | issue: github#431 | branch: feature/E28-T01-epic-criteria-ids | pr: #432 (8809ef0) | depends: none
Goal: A criterion of an epic has an ID, and `epic check` finds the ones that do not.
- [x] E28-T01-C1: A criterion of the epic is a line `- E28-C1: <text>` or `- E28-C1 [manual]: <text>`; the reader gives its ID, its mark and its text.
- [x] E28-T01-C2: `epic check` of a draft epic refuses, with the line of each: a criterion without an ID, an ID of another epic, an ID that stands twice, an ID of a task (`E28-T01-C1`) and the mark `[epic]`; the message shows the right form.
- [x] E28-T01-C3: An approved epic, or one without a status, that has no ID in any line passes `epic check` as before; when one line has an ID, every line must.
- [x] E28-T01-C4: The frame that `epic start` and `fix start` write shows the form in its comment.
- [x] E28-T01-C5: The release notes, the issue of the epic and the text of its pull request show the criterion with its ID.
Out of scope: the proof and the acceptance (T02); changing epics that exist
Documents: docs/commands.md, docs/devflow-product-plan.md (6.5)

## T02 epic-criteria-proof
status: completed | issue: github#433 | branch: feature/E28-T02-epic-criteria-proof | pr: #434 (a5fd833) | depends: T01
Goal: `epic verify` proves each criterion of the epic, and `epic accept` asks the manual ones.
- [x] E28-T02-C1: `epic verify` and `fix verify` write a row for each criterion of the epic that has an ID: green, red or empty by the lines of every check that ran, and open for a manual one.
- [x] E28-T02-C2: A criterion of the epic that is red or empty makes the proof not verified; the message names its ID and the form of the line that is missing.
- [x] E28-T02-C3: When the done tasks have only manual criteria, the lines of the checks are still read for the criteria of the epic.
- [x] E28-T02-C4: The demo lists every criterion of the epic with its tests.
- [x] E28-T02-C5: `epic accept` asks each open criterion of the epic, writes the answer into the proof and refuses on anything but yes.
- [x] E28-T02-C6: An epic without IDs gets no such rows and is verified and accepted as before.
Out of scope: the check of the form (T01); the lock (T03)
Documents: docs/commands.md, docs/devflow-product-plan.md (6.8)

## T03 epic-criteria-locked
status: completed | issue: github#439 | branch: feature/E28-T03-epic-criteria-locked | pr: #440 (df04032) | depends: T01
Goal: What the developer approved as the criteria of the epic changes only with the developer.
- [x] E28-T03-C1: `epic check` refuses a criterion of the approved epic that is gone, changed or relabelled, and names it and `devflow epic update`.
- [x] E28-T03-C2: `epic update` shows a changed criterion of the epic beside those of the tasks, and `epic update --approved "<reason>"` records it in the change log.
- [x] E28-T03-C3: A criterion added to the epic after the approval needs `epic update --approved` too.
- [x] E28-T03-C4: An epic that was approved without IDs has no such lock.
Out of scope: the words around the criteria (goal, decisions)
Documents: docs/commands.md (no change: it already describes the lock, written with E28-T05), docs/devflow-product-plan.md (6.5, 6.7) (no change: it already describes the lock, written with E28-T05)

## T04 protected-writes
status: completed | issue: github#435 | branch: feature/E28-T04-protected-writes | pr: #436 (e16c6c2) | depends: none
Goal: No command that passes without a question writes a file that only devflow or the developer writes.
- [x] E28-T04-C1: Every redirection that writes (`>`, `>>`, `>|`, `>&`, `&>`, `<>`, with a number in front too) has its file as a target, and a copy of a descriptor (`2>&1`, `>&-`) has none.
- [x] E28-T04-C2: The target is read from the folder that a `cd` in front leads to; when that folder is not known, the redirection is asked.
- [x] E28-T04-C3: A harmless program with an option or an argument that writes a file or starts a program (`sort -o`, `uniq IN OUT`, `tree -o`, `rg --pre`) is asked, and `touch` or `mkdir` of a protected path is refused.
- [x] E28-T04-C4: `sed`, `awk` and `find` are asked when their program can write or run something, and a use that only reads passes as before.
Out of scope: what a program of `run:` or of a check does itself
Documents: docs/commands.md

## T05 approval-mark
status: completed | issue: github#437 | branch: feature/E28-T05-approval-mark | pr: #438 (1435579) | depends: T04
Goal: The command of an approval works for an agent only after the hook asked the developer, and no approval is written by hand.
- [x] E28-T05-C1: The commands with `--approved` of `product check`, `plan check`, `plan change`, `epic start`, `epic update` and `epic cancel` are refused for a marked agent or without a terminal when no valid mark is there; in the terminal of the developer they run as before.
- [x] E28-T05-C2: When the hook of a tool that can ask asks for such a command, it leaves a mark for this command and this content, and the command runs with it.
- [x] E28-T05-C3: A mark counts only for the same words and reason, the same content and a short time; anything else is refused, and the hook asks again.
- [x] E28-T05-C4: A success uses the mark up; a command that stops half way keeps it, and its second run is not asked again while the content is the same.
- [x] E28-T05-C5: After a no, the same command is asked again.
- [x] E28-T05-C6: A tool that cannot ask is refused with the advice to run the command in a terminal, and an approval command that stands as a check or in `run:` is still asked.
- [x] E28-T05-C7: An edit or a redirection of an agent that turns the status of `product.md`, `plan.md` or `epic.md` from draft into accepted is blocked; every other edit of these files is as before.
Out of scope: an agent that writes the mark on purpose
Documents: docs/commands.md, docs/agent-adapters.md, docs/devflow-product-plan.md (section 9)

## T06 kit-merge-asked
status: completed | issue: github#441 | branch: feature/E28-T06-kit-merge-asked | pr: #442 (81b36db) | depends: none
Goal: A merge of a `kit/` branch is always the developer's.
- [x] E28-T06-C1: The merge of a pull request whose head is a `kit/` branch is asked, whatever its base, also when the right for merges is granted.
- [x] E28-T06-C2: The merge of a pull request from another head into `develop` is asked no more than before.
- [x] E28-T06-C3: When the head cannot be found, the merge is asked.
- [x] E28-T06-C4: The contract of the host gives base and head by one operation; the adapters, the list of operations and docs/forge-adapters.md agree, and the core names no host.
- [x] E28-T06-C5: A local `git merge` or `git pull` that names a `kit/` branch, here or on a remote, is asked on any branch.
Out of scope: a change of the table of rights; finding changes of the kit by path
Documents: docs/forge-adapters.md (no change: it already names `pull_request_ends`, written with E28-T05), docs/devflow-product-plan.md (section 9) (no change: it already describes the merge of a `kit/` branch, written with E28-T05)

## T07 docs-branch-code
status: completed | issue: github#443 | branch: feature/E28-T07-docs-branch-code | pr: #444 (fc20926) | depends: none
Goal: A `docs/` branch brings no code into `develop`, and an agent does not move a permanent branch with git.
- [x] E28-T07-C1: A commit on a `docs/` branch with a file that is not under `docs/`, not Markdown and not `.gitignore` is refused; the files are named with the advice to move the code to an epic; a commit of documents only and a merge commit pass as before.
- [x] E28-T07-C2: A `docs/` branch may change `.devflow/config.yml` in a project without code, or when the configuration of `develop` cannot be read; otherwise it is refused.
- [x] E28-T07-C3: A push of a `docs/` branch whose changes against `develop` hold such a file is refused.
- [x] E28-T07-C4: On `main`, `develop` or `gh-pages`, `git merge`, `rebase`, `reset`, `cherry-pick`, `revert` and `am` of an agent are blocked, and `git pull` when it names another branch than the one it follows.
- [x] E28-T07-C5: A command of an agent that moves a permanent branch from another branch (`update-ref`, `branch -f`, `checkout -B`, `switch -C`, `fetch <remote> <ref>:develop`) is blocked.
- [x] E28-T07-C6: `git switch develop`, `git pull`, commands that read, and `git merge develop` on an epic branch pass as before.
- [x] E28-T07-C7: When a task cannot start because the configuration of an open epic cannot be read, the message names the way over a `docs/` branch.
Out of scope: stopping the developer in their own terminal
Documents: docs/commands.md, docs/devflow-product-plan.md (5.1)

## T08 empty-checks
status: completed | issue: github#445 | branch: feature/E28-T08-empty-checks | pr: #446 (f9d6e42) | depends: none
Goal: A check that does nothing is not green, and no agent fills in a check without a question.
- [x] E28-T08-C1: `true`, `:`, `exit`, `exit 0` and a lone `echo` or `printf` count as no command wherever a check runs; they write no green row, and the message names `not_applicable` with its reason.
- [x] E28-T08-C2: A real command that only starts with these words (`true && cargo test`, `echo x | sh x.sh`) is a command.
- [x] E28-T08-C3: An edit of an agent that sets a check to a command that does nothing is blocked.
- [x] E28-T08-C4: An empty, a missing and a not applicable check behave as before.
- [x] E28-T08-C5: A write of an agent that fills in a check command, `setup:` or `version:` for the first time is asked, and one that fills in nothing new is not.
Out of scope: judging whether a real command is a good test
Documents: docs/commands.md (no change: written with E28-T05), docs/devflow-product-plan.md (no change: written with E28-T05)

## T09 close-the-gates
status: completed | issue: github#447 | branch: feature/E28-T09-close-the-gates | pr: #448 (0530956) | depends: T01, T02, T03, T04, T05, T06, T07, T08
Goal: Each criterion of the epic has its test, and the findings are tried again.
- [x] E28-T09-C1: For each criterion E28-C1 to E28-C9 a functional test of the real program that carries its ID passes.
- [x] E28-T09-C2 [manual]: In the container of the field test, G04, G16, G27, G29, G32 and G33 are tried again with a Node project, and the result of each is written into the field test note; the log is shown to the developer.
Out of scope: new rules
Documents: docs/brainstorm/2026-12-28-field-test.md
