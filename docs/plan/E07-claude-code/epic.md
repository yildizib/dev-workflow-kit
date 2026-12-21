# E07 claude-code

Status: accepted (2026-12-22)

Issue: github#191

Goal: The agent works alone where it has the right, asks where it has not, and a new session continues from one file.

Out of scope: Codex and OpenCode adapters, releases and the steps of a release (E09), closing an epic by pull request (E08)

## Epic criteria

- Where the developer granted a right and the proof of the step is complete, the agent's step (a git, a tracker or a devflow command) runs without a question; where the right is not granted, the hook makes the agent ask; where the proof is missing, the step stops and names the missing check.
- What is always the developer's is asked of the developer whatever is granted, and what is always blocked (force push, a direct commit or push to a permanent branch, skipped hooks, hand edits of rights, proofs, locked criteria, the kit and the hooks) is refused.
- A new session, or a new agent, continues from `docs/session.md` and `devflow session start` alone: where the work stopped, what waits for the developer, and the next step as one command.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **One core, thin layers.** The adapter for Claude Code only reads the input of an event and writes the answer; every decision is made by the same functions that the commands use (product document, section 10).
- **The adapter fails closed.** Input that cannot be read, a tool that is not known and a command that cannot be taken apart are asked or blocked, never allowed.
- **A right belongs to the kind of step, not to the tool** (section 9): `gh issue create` and `devflow task start` need the same right, and an unknown writing command such as `gh api` is asked.
- **Rights live inside `.git`** of the clone (`.git/devflow/rights`): not committed, no dirty working tree, and no travel to another machine. Only the developer grants and revokes: a marked command is refused, and a terminal that asks is needed.
- **The mark and the model** follow decision record 0007: `CLAUDE_CODE_CHILD_SESSION=1` marks a command of the agent, and the PreToolUse hook writes the model to `.git/devflow/agent/<session id>`.
- **The answers follow the hook format of Claude Code**: `allow`, `ask` or `deny` with a reason, as JSON on stdout. The tests feed the events as files and never start Claude Code.
- **`docs/session.md` is ignored by git** (it describes one working copy at one moment) and is overwritten at every stop. The facts are written by the script; the agent adds only notes.
- **The hooks are written into `.claude/settings.json`** of the project by devflow, next to what the project has there; devflow touches only its own entries.

## Change log

- 2026-12-22: T08: The epic review found that the always blocked steps can be reached another way round (hooks skipped by git -c or git config, a permanent branch entered in the same command line, redirections into files that commands write); the developer asked to add T08 for it
