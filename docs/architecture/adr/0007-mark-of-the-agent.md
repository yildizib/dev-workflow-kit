# 0007: How a command of the agent is marked

Status: accepted (2026-12-21)

## Context

A git hook must know whether the agent or the developer commits (AI tag, secret review), and a step of the developer must refuse the agent. The tag also needs the name of the model.

## Decision

For Claude Code:

1. **Mark.** `CLAUDE_CODE_CHILD_SESSION=1` in the environment marks a command of the agent. Claude Code sets it for the commands it starts, so devflow does not rewrite any command.
2. **Not `CLAUDECODE`.** IDE extensions set it in the developer's own terminal too.
3. **Model.** The PreToolUse hook gets the `model` in its input. It writes the name to `.git/devflow/agent/<session id>`; the git hook finds the file through `CLAUDE_CODE_SESSION_ID`. A suffix such as `[1m]` is cut off. The name is written before every command, so a change of the model during a session is followed.
4. **Unknown model.** The commit is refused, and the message says that the agent hooks are not active. No name is guessed.
5. **A command typed with `!`.** It counts as the agent's, because Claude Code marks it too and a git hook cannot tell the two apart. The developer runs their own commits and developer-only steps in a normal terminal, and the message of a refusal says so.

## Evidence

Claude Code 2.1.352 on macOS, 2026-12-21:

| Question | Result |
|---|---|
| Does a git hook see the mark? | Yes: `git commit` run by the agent, tried in a separate repository |
| Is a command without the mark seen as the developer's? | Yes, tried with the variable removed |
| Is the `model` in the input of PreToolUse? | Yes: `claude-opus-5-5`, tried with `claude -p` in a separate repository; documented for 2.1.345 or later |
| Does the git hook see the same session as PreToolUse? | Yes: `CLAUDE_CODE_SESSION_ID` was equal to the `session_id` in the input |
| Is a command typed by the developer with `!` marked? | Yes: `CLAUDE_CODE_CHILD_SESSION=1`, tried in an interactive session |
| Does PreToolUse run for a command typed with `!`? | No: only the SessionStart hook had run |
| Is a command in the Terminal panel of the desktop app marked? | No: both variables were empty |

Rewriting the command in the hook (`updatedInput`) was dropped: in auto mode Claude Code can refuse a changed command.

## Consequences

- Claude Code 2.1.345 or later is needed; `devflow setup check` checks it.
- New hooks may need a new session: a settings file created during a running session was not picked up in the trial.
- A commit typed with `!` is refused when the agent has run no command in that session yet, because no model name was written; later it needs the agent's tag and secret review.
- The mark prevents accidents, not intent: an agent can remove a variable.
