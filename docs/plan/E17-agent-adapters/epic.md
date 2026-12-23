# E17 agent-adapters

Status: accepted (2026-12-22)

Issue: github#246

Goal: Codex and OpenCode are held to the same rights, proofs and bans as Claude Code, through adapters that do not touch the core.

Out of scope: further agent tools

## Epic criteria

- No file under `src/core` changes its rules for a tool: Codex and OpenCode are each one adapter and one line in the registry, and the architecture rule of E16 still holds.
- `devflow setup codex` and `devflow setup opencode` set up the hooks of the tool and take only their own away, beside whatever the project already has.
- In a real session of each tool, a hand edit of a protected file and a push to `main` are denied, and a step that only the developer may run is refused to the agent.
- A right that the developer granted passes without a question in each tool.
- `init` and `migrate kit` set up the agent tools that the developer chooses.
- Claude Code behaves as before: its tests pass with the same expectations.

## Decisions

- A tool that cannot ask has every ask turned into a block (E16): Codex does not support `ask`, and the plugin of OpenCode can only block, so an ask is a block with the reason.
- For OpenCode, what can be asked or allowed is decided by the `permission` block of `opencode.json`; the plugin only blocks.
- Neither tool is assumed to set a mark: the steps of the developer rest on the terminal alone (decision record 0007), and each adapter proves in a real session that its commands do not come from an interactive terminal.
- Each claim about a tool is checked against the version of that day when its task starts; the criteria of that task carry the answer.

## Change log

- 2026-12-22: T02: OpenCode 2.6.6 has the V2 plugin API (only before and after a tool) and the permissions rule array; the developer approved the new wording of E17-T02-C1 and C3 on 2026-12-22
- 2026-12-22: T03: the command migrate kit does not exist yet (E10); the developer approved that E17-T03-C1 names init only, on 2026-12-22
