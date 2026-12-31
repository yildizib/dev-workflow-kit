# E28 gates

Status: accepted (2026-12-29)

Issue: github#430

Goal: The gates that the product document describes hold: criteria of an epic, approvals, `kit/` and `docs/` branches, and checks that check something.

Out of scope: an agent that forges the mark of an approval on purpose; a change of the table of rights; stopping the developer in their own terminal

## Epic criteria

- E28-C1: `epic check` of a draft epic names every criterion of the epic that has no ID, the ID of another epic or an ID twice, with its line; an epic that was approved before the rule, without IDs, still passes.
- E28-C2: `epic verify` writes a row for every criterion of the epic itself: green when a test with its ID passed and none failed, red when one failed; a criterion without a line and without `[manual]` stops the proof and is named.
- E28-C3: `epic accept` asks the developer for every open `[manual]` criterion of the epic itself, and the demo lists the criteria of the epic.
- E28-C4: After the approval, a criterion of the epic that is removed, changed, relabelled or added is refused until `epic update --approved` records it.
- E28-C5: An agent's command with `--approved` is refused unless the hook asked the developer for this command and this content; a success uses the mark up, and a command that stops half way keeps it.
- E28-C6: An edit or a redirection of an agent that turns `Status: draft` into `Status: accepted` in `product.md`, `plan.md` or `epic.md` is blocked, and no command that passes without a question writes a protected file.
- E28-C7: A merge of a `kit/` branch is always asked, by a pull request and by a local `git merge`, also when the right for merges is granted.
- E28-C8: A commit or a push of a `docs/` branch with code is refused, and an agent cannot move `develop` with git commands on this machine.
- E28-C9: A check command that does nothing (`true`, `:`, `exit 0`, a lone `echo`) is no check, and the message names `not_applicable`; the first filling of a check command by an agent is asked.
- E28-C10 [manual]: G04, G16, G27, G29, G32 and G33 are tried again in the container of the field test with the program of this epic, and none of them can be passed by accident.

## Decisions

- A criterion of an epic is written `- E28-C1: <text>` or `- E28-C1 [manual]: <text>`. The IDs are unique and carry the number of the epic; gaps are allowed. `[epic]` on it is a mistake, because it is about the whole epic already.
- The rule of the IDs holds for a draft, and for an approved epic as soon as one line has an ID. An approved epic without any ID stays as it is.
- The criteria of the epic are locked after the approval, as those of the tasks are. Without the lock an agent could delete a hard criterion or call it manual.
- The mark of an approval lies in `.git/devflow/`. It stops an accident, not a forgery. The holes of the hook that let a command write there are closed first (T04).
- A tool that cannot ask leaves no mark; the developer runs the command in a terminal.
- A hand-written `Status: accepted` is blocked, because one edit would walk around the mark.
- A `kit/` branch is known by its name, not by the files it changes.
- The ban on moving `develop` on this machine holds for the agent only. Stopping the developer too would need a fourth git hook.
- A `docs/` branch may correct `.devflow/config.yml` when the configuration of `develop` cannot be read, and the message names this way. A project with an old `results:` and an open epic goes on through it.
- The first filling of a check command, `setup:` and `version:` by an agent is asked, because a check command runs without a question since E27.
- A check by a second AI is left out; it needs its own decision on privacy and cost.

## Change log
