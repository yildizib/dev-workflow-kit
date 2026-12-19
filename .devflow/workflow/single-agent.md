# Single Agent

**One agent does all the work, in one session, one step at a time.** Sub-agents, agent teams and multi-agent workflows are not used, whatever the size of the task. This also holds when a tool, a skill or a plugin suggests delegating.

Why: every handoff loses context, parallel agents can contradict each other or edit the same files, their mistakes are hard to notice from a summary, and they multiply the token cost.

## Roles instead of agents

The same agent may change roles. Say which role you are in when you switch, and finish one role before the next:

| Role | Does | Finishes when |
|---|---|---|
| Planner | Writes the epic, sub-tasks and acceptance criteria | Every criterion is testable |
| Developer | Writes the test and the code for one sub-task | Quick layer green |
| Reviewer | Rereads the diff from scratch against the criteria, looks for what is wrong and tries it out | Findings are fixed or written down |
| QA | Runs the gate and reads the report | The report is green, or the failures are reported |

In the reviewer role, start from the diff and the criteria, not from your memory of writing the code.

## When a task feels too big

- Split it into sub-tasks and do them in order.
- For a wide search, search with narrow patterns and read only the relevant parts.
- If the context fills up, update `docs/plan/STATUS.md` and continue in a new session ([session handoff](session-handoff.md)).

Background commands (for example the full QA) are not agents and are allowed.

## Enforcement

In Claude Code, `.devflow/scripts/hooks/single-agent-guard.py` (wired in `.claude/settings.json`) denies the `Agent`, `Task` and `Workflow` tools and shows a warning in the session. Codex and OpenCode have no such hook here; there the rule relies on `AGENTS.md`.
