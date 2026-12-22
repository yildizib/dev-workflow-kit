# E16 agent-core

Status: accepted (2026-12-22)

Issue: github#232

Goal: The core of devflow knows no agent by name; Claude Code becomes the first adapter of a contract that every agent tool can fill.

Out of scope: Codex and OpenCode (E17), a public and versioned contract

## Epic criteria

- No file under `src/core` names an agent tool or one of its files, variables or tools, and a test of the project fails when one does.
- Claude Code behaves as before: the tests of its hooks, of `setup claude`, of the AI tag and of the steps of the developer pass with the same expectations as on `develop`.
- A tool that fills the contract is added by one adapter and one line in the registry, with no change under `src/core`; a test adapter inside the contract tests proves it.
- The protected files and the marks of the agent that the core uses are the union of what every registered adapter names, so a hook of one tool cannot be switched off from another.
- `devflow setup <agent>`, `devflow setup check` and `devflow status` run through the registry, and an unknown agent is refused with the names that exist.
- The steps that only the developer may run stay refused to an agent in a tool that sets no mark, as decision record 0007 now says.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **E16 carries out decision record 0006, it adds no new principle.** That record already says a new agent tool is a new adapter and changes no rule. The neutral parts (event, tool kind, decision, the contract) live in `core` and are pure; whatever reads the environment, runs `claude --version` or writes a settings file lives in `adapters`.
- **Claude Code stays in this epic, as the first adapter.** An abstraction with no user is a guess, and its gaps would show only in E17. The existing tests of the Claude hooks are the proof that nothing changed.
- **The neutral format is internal for now.** It is documented in a decision record, but there is no promise of versions or compatibility (the developer, 2026-12-22). A public contract is revisited after E17.
- **An agent that cannot ask is blocked, in the core.** The adapter says whether it can ask; the core turns every ask into a block with the reason when it cannot. No adapter repeats that rule.
- **The mark of the agent is a border of the core, so it has its own task.** `agent::is_running()` decides in nine places which steps are the developer's and where the AI tag and the secret review are demanded. How it stays safe for a tool without a mark (terminal only, a token from the adapter, or both) is decided in the first step of E16-T03, as the rewrite of decision record 0007.
- **Source:** `docs/brainstorm/2026-12-22-agent-adapters.md`.

## Change log

- 2026-12-22: T02, T03: The marks of the agent moved from E16-T02-C4 to E16-T03-C2; T02 keeps only the protected files (approved by the developer 2026-12-22)
- 2026-12-22: T03: E16-T03-C4 states what the code does today: the adapter reads the session and the model, the hook records them; the enforcement that decision record 0007 describes is a debt (approved by the developer 2026-12-22)
