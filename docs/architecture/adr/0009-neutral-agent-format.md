# 0009: One format between an agent tool and the core

Status: accepted (2026-12-22)

## Context

Decision record 0006 says that a new agent tool is a new adapter and changes no rule. Until E16 the core did not keep that promise: the decision of a step took the words of Claude Code (tool names, JSON fields, file names) in several places. A second tool could not be added without changing the core.

## Decision

The core knows what an agent wants to do in one format that names no tool (`src/core/agent.rs`):

1. **Event.** `SessionStart`, `SessionEnd`, `BeforeTool`, `AfterTool` and `Stop`. `devflow hook <name>` stands for one of them: `session-start`, `session-end`, `pre-tool-use`, `post-tool-use` and `stop`.
2. **Tool.** The kind of tool, and nothing else of it:
   - `Shell`: the command line as a whole.
   - `Edit`: the file (from the root of the project) and the content it would have afterwards. The old content is no part of the tool; the caller reads it, because only the project knows it.
   - `SubAgent`: a tool that starts another agent. It is blocked, because one agent works here.
   - `Other`: a tool that devflow has no rule for, with its name for the message. It is asked.
3. **Decision.** `Allow`, `Ask` with a reason, or `Block` with a reason. `Block` was called `Deny` before; the word of Claude Code for it stays in the Claude Code adapter.
4. **Who turns what.** An adapter turns the words of its tool into these types and turns the decision back into the format of its tool. A tool that only looks (reading, searching) is left out by the adapter and gets no decision. The core decides with the functions of `steps` and `edits`, which take these types.

## The contract of an adapter

An adapter fills the trait `Adapter` (`src/core/adapter.rs`; no file, no process). It tells devflow:

- its `name`, as in `devflow setup <name>`;
- whether it `can_ask` the developer. For a tool that cannot, the core turns every ask into a block that gives the reason (`without_ask`), once, so no adapter repeats the rule;
- the `Kind` of each of its tools, by the name that the tool gives it: `Shell`, `Edit`, `SubAgent`, `Harmless` (only looks; no decision) or `Unknown` (asked);
- the files that the hand of the agent never changes (`Protected`: the path, what it is, and whether it also holds for a path that leads into the project from any depth);
- how it reads the event of its tool (`read`): the folder, the session and model, and the tool as a `Request` (a shell command, a change of a file as a `Change`, another agent, a harmless tool, or one that is not known), and how it writes the answers of its tool (`decision_text`, `context_text`, `hold_back_text`);
- its guide file, the file that holds its hooks, and how its hooks are added and taken away: from the text of the file to the new text, so that the reading and the writing of the file stay with the caller.

The registry (`src/adapters/agents.rs`) lists the adapters by name; a name that is not in it is refused with the names that are. A tool is added there with one line. The protected files that the core uses are the **union over every adapter**, each once, whatever tool is at work: the hooks of one tool cannot be switched off from another. What devflow writes itself (the git hooks, `.devflow/`, the proofs, the rights) is protected by the core and belongs to no adapter.

## Consequences

- The format is **internal for now**: it is written down here, but there is no promise of versions or of compatibility. A public contract is revisited after E17 (the developer, 2026-12-22).
- The reading of the JSON of Claude Code and the writing of its answers are in its adapter; `src/cli/hook` only asks the registry.
- The mark of the agent (E16-T03, which rewrites decision record 0007) builds on this record.
