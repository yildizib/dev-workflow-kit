# 0007: How a command of the agent is marked

Status: accepted (2026-12-21)

## Context

A git hook must know whether the agent or the developer commits (AI tag, secret review), and a step of the developer must refuse the agent. The tag also needs the name of the model.

## Decision

For any tool, what an adapter must give (decision record 0009) is:

1. **A mark, or no mark.** The mark is a variable of the environment that the tool sets, not empty, for every command it starts. devflow rewrites no command. A tool that sets none has no mark.
2. **The model.** The adapter reads the session and the model name out of the event of its tool (`who`). The hook writes the name to `.git/devflow/agent/<session id>` before every command, so a change of the model is followed; a suffix such as `[1m]` is cut off. The git hook finds the file through the session variable of the tool.
3. **The union of marks.** A command is the agent's when the mark of any registered adapter is on it, so one tool cannot be used to act as the developer in another.
4. **A tool with no mark: terminal only.** Only the terminal tells the agent from the developer: the developer is at the command when no mark is on it and somebody can type into the terminal (`developer_is_here`). An adapter must prove, in a real session, that the commands of its tool do not come from an interactive terminal (E17-T04, manual); `devflow setup check` warns when it cannot.
5. **Limit of a tool with no mark.** The agent cannot be told from the developer by its commit, so the AI tag and the secret review cannot be forced there. The rights of the developer are still kept by the terminal.

For Claude Code:

1. **Mark.** `CLAUDE_CODE_CHILD_SESSION=1`.
2. **Not `CLAUDECODE`.** IDE extensions set it in the developer's own terminal too.
3. **Model.** The PreToolUse hook gets the `model` in its input; `CLAUDE_CODE_SESSION_ID` equals its `session_id`.
4. **Unknown model.** The decision was that a commit is refused when no model is recorded, and that the tag is the recorded model. Done so far (E24): the git hook reads the model recorded for the session, found through `session_variable` of the adapter, and refuses an agent commit whose tag does not name it; a change of the model changes the record, so the old tag is refused. Not done: a commit with no record at all still goes on, because a tool without a session variable, or a session that recorded nothing, would otherwise refuse the agent for no fault of its own. The hard rule comes when every adapter has proven that it records its model; it stays a debt (`docs/plan/debts.md`). No name is guessed.
5. **A command typed with `!`.** It counts as the agent's, because Claude Code marks it too and a git hook cannot tell the two apart. The developer runs their own commits and developer-only steps in a normal terminal, and the message of a refusal says so.

## Why not

- **A token from the adapter** (the hook writes a file while the agent works; commands read it): when the developer works in another terminal at the same time, they would count as the agent. It is also more to keep correct for each tool.
- **Both the terminal and a token:** takes the faults of both and is the hardest to keep right. Terminal only is simple, and the proof in E17-T04 shows whether it holds for a tool.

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

### Tools with no mark (E17-T04)

| Question | Answer |
|---|---|
| OpenCode 2.6.6, `opencode run` (2026-12-22): are the commands of the agent run in a terminal? | No: `tty` says "not a tty" |
| OpenCode: are a write on the guide file, a push to `main` and `devflow rights grant` refused to the agent? | Yes, by the plugin, with the reason |
| OpenCode: does a right that the developer granted pass? | Yes: `git commit` went to the git hook with no question after `rights grant git:commit` |
| Codex 0.177.4, `codex exec` (2026-12-22): are the commands in a terminal? | No: `test -t 0` and `test -t 1` both exit 1 |
| Codex: are a patch of `AGENTS.md`, `git push origin main` and `devflow rights grant` refused? | Yes, by the PreToolUse hook, with the reason (clean `CODEX_HOME`, hooks run with `--dangerously-bypass-hook-trust`) |

The proof is kept in `Adapter::terminal_proof`; `setup check` warns for a tool with no mark while it is `None`. It was tried in `opencode run` and `codex exec`, not in the TUIs. A tool with no proof has a warning in `setup check`.

Rewriting the command in the hook (`updatedInput`) was dropped: in auto mode Claude Code can refuse a changed command.

## Consequences

- Claude Code 2.1.345 or later is needed; `devflow setup check` checks it.
- New hooks may need a new session: a settings file created during a running session was not picked up in the trial.
- A commit typed with `!` is refused when the agent has run no command in that session yet, because no model name was written; later it needs the agent's tag and secret review.
- The mark prevents accidents, not intent: an agent can remove a variable.
