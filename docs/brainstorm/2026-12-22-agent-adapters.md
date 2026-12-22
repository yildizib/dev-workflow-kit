# agent-adapters

Status: planned as E14, E15, E16, E17 (2026-12-22)

## Question

Can `devflow setup <agent>` give every agent tool the same enforcement, with a core that knows no agent by name? Product document section 10 already plans "one core, thin adapters"; so far only Claude Code has one, and its details are spread through the core.

## What we know

**Sources.** Codex: developers.openai.com Codex hooks page and guides that quote it. OpenCode: opencode.ai plugin docs and the issue tracker (permission.ask, issues 22311 and 7006). Read on 2026-12-22; both tools change fast, so each claim must be checked again when its task starts.

**Claude Code (exists).** Shell hooks in `.claude/settings.json`: `PreToolUse`, `PostToolUse`, `Stop`, `SessionStart`, `SessionEnd`. A hook can allow, ask or deny. The model name reaches the hook (Claude Code 2.1.345 or later). `CLAUDE_CODE_CHILD_SESSION` marks a command of the agent (decision record 0007).

**Codex.**
- Hooks lie in `hooks.json` or inline `[hooks]` in `config.toml`; the project scope is `.codex/hooks.json`.
- Events: `PreToolUse`, `SessionStart`, `SessionEnd`, `Stop`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `PreCompact`, `PostCompact`. The shape is close to Claude Code's (`matcher`, `type = "command"`, `permissionDecision`).
- `permissionDecision: "deny"` blocks. **`"ask"` is parsed but not supported: Codex reports a failed hook and continues the tool call.** An adapter must turn every ask into a deny.
- File edits arrive as `apply_patch`; a matcher may say `Edit` or `Write`, but the event still names `apply_patch`.
- Hooks that are not managed must be reviewed and trusted by the developer before they run.
- `SessionEnd` has a timeout of 1 second (up to 3); `session stop` must fit in it.
- The model name was not found in the hook input.

**OpenCode.**
- A hook is not a shell command: a plugin is a JS or TS function that returns hooks; files in `.opencode/plugins/` or the `plugin` array of `opencode.json`.
- `tool.execute.before` blocks by throwing an error; it cannot ask.
- `permission.ask` is in the 1.x types **but is never called in 1.x** (v2 replaces it with `permission.evaluate`). The `permission` block of `opencode.json` (`allow`, `ask`, `deny`, last matching rule wins) can ask, by pattern only.
- An `event` hook sees every bus event (sessions); the model is in `chat.params` and `chat.headers`. A plugin can call `devflow hook` as a subprocess, so the decision stays in the core.
- The session that wrote this note runs in OpenCode: a live test bed.

**devflow today: where the core knows Claude Code (read in the code).**
1. **Mark of the agent.** `agent::is_running()` reads `CLAUDE_CODE_CHILD_SESSION` and decides in 9 places: the steps only the developer may run (`epic accept`, `task finish` approval, `rights grant`), the tag `AI-<vendor>-<model>` (`epic start`, `epic close`, `task finish`, `sync push`) and the secret review (`secrets`, git hook). In a tool without the variable only `terminal::is_interactive()` protects. This is the security border, not a tidy-up.
2. **Hook input and output** (`src/cli/hook/pre_tool_use.rs`, `events.rs`): Claude's JSON (`tool_name`, `tool_input`, `hookSpecificOutput`, `permissionDecision`), fixed tool names (`Bash`, `Edit`, `Write`, `MultiEdit`, `NotebookEdit`, `Task`, `Agent`) and the model file `.git/devflow/agent/<session>` found through `CLAUDE_CODE_SESSION_ID`.
3. **Fixed names in the core:** `core/edits.rs` (`.claude/settings.json`, `settings.local.json`, `CLAUDE.md`), `core/kit.rs` (`CLAUDE.md` is a kit file), `core/checks.rs` (`CLAUDE.md` counts as a document), `core/agent_hooks.rs` (the whole file writes `.claude/settings.json`).
4. **Commands and reports:** `cli.rs` (`setup claude`, help), `cli/claude.rs`, `cli/setup.rs` (the "claude code" part of `setup check`), `cli/status.rs` (the line about Claude Code hooks), `cli/init/existing.rs` (rule for an existing `CLAUDE.md`).
5. **Not touched:** the format of the tag (`message.rs`; `Anthropic` there is only an example), the secret patterns, the rights and proof logic, plan, epic and task commands, the git hooks.
6. **Tests:** `tests/functional/claude_hooks.rs`, `hook_tool.rs`, `hook_edit.rs`, `init_existing.rs`, `setup.rs`, `hook_secrets.rs`, `hook_message.rs` become the tests of the Claude adapter and prove that its behaviour did not change. Unit tests of the core move to neutral events.

## Options

1. **One epic, all adapters.** Simple, but large; E09 was split for the same reason.
2. **E16 generic core with Claude Code as the first adapter, E17 Codex and OpenCode.** The abstraction is proven by a real adapter in the same epic (no speculative layer), and E17 adds agents without touching the core. Chosen.
3. **Generic core without any adapter first.** Rejected: an abstraction with no user is guessed, and its gaps show only in E17.

## Open questions

- [x] Does Claude Code stay in E16? Yes: it is the first implementation of the contract; its tests prove that behaviour is unchanged.
- [x] Must the core know no agent by name? Yes, everything specific lives in the adapters; protected files and marks are the union of all registered adapters, so one agent cannot switch off the hooks of another.
- [x] Is the neutral event and decision format a public contract? No, internal for now: documented, but no promise of versions or compatibility. Revisit after E17.
- [x] Which release carries E16 and E17? A new must-have of release 0.2.0 (the numbers do not shift).
- [x] Where no mark exists (OpenCode, maybe Codex), what makes the steps only the developer may run safe? Settled in the first step of E16-T03, as the rewrite of decision record 0007 (terminal only, a token from the adapter, or both); its criteria carry the answer.
- [x] Does the developer use Codex? Yes, so `setup codex` is planned with OpenCode in E17.
- [x] Codex trust: does `setup codex` only write the file and say "review it", or can it find out whether it is trusted? Settled in the first step of E17-T01 against the Codex version of that day; its criteria carry the answer.
- [x] Model name for Codex: where does it come from? Settled in the first step of E17-T01 against the Codex version of that day; its criteria carry the answer.

## Direction

Option 2. Decided: the core is generic; Claude Code becomes the first adapter without a change of behaviour; the neutral contract and the registry are built in E16, Codex and OpenCode follow in E17. The first work of 0.2.0 is E16, before E14 (E14 later: the real session test of the Claude hooks then runs against the adapter, and the existing Claude tests are the reference until then).

## Rough tasks

Sketch only; the real tasks come with the plan.

- **E16 agent-core** (generic core, Claude Code as the first adapter): T01 neutral event and decision format (event kinds, tool kinds `shell`, `edit`, `subagent`, `other`; allow, ask, deny with reason); T02 adapter contract and registry (can it ask, tool names to kinds, marker, model source, protected files, guide file, set up and remove); T03 mark of the agent and model source as a border of the core, decision record 0007 rewritten; T04 the Claude Code adapter, behaviour unchanged (items 2 to 4 above move into it); T05 `setup <agent>`, `setup check` and `status` through the registry; T06 contract tests and an architecture rule: no agent name under `src/core`.
- **E17 agent-adapters** (Codex and OpenCode): T01 `setup codex`; T02 `setup opencode`; T03 `init` and `migrate kit` choose the agent; T04 tests in real sessions of both tools ([manual]).
