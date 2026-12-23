# E16 agent-core: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E16-T01-C2 [epic]: ..., and one
that no test can prove E16-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E16-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 neutral-format
status: completed | issue: github#233 | branch: feature/E16-T01-neutral-format | pr: #234 (95694ab) | depends: none
Goal: The core has one format for what an agent wants to do and for what devflow answers, without a word of any tool.
- [x] E16-T01-C1: `src/core` holds the neutral event (session start, session end, before a tool, after a tool, stop), the tool kinds `shell`, `edit`, `subagent` and `other` with what each carries (the command; the file and its new content; nothing more), and the decision allow, ask or block with its reason.
- [x] E16-T01-C2: The functions of the core that today decide for a step of the agent (`steps`, `edits`) take these types, and their unit tests pass with the same expectations.
- [x] E16-T01-C3: A decision record names the format and says that it is internal for now.
Out of scope: reading or writing the format of any tool, the registry, the mark of the agent
Documents: docs/architecture/adr (new record)

## T02 adapter-contract
status: completed | issue: github#235 | branch: feature/E16-T02-adapter-contract | pr: #236 (020083f) | depends: T01
Goal: What an agent tool has to tell devflow is one contract, and every adapter is found in one registry.
- [x] E16-T02-C1: The contract in `src/core` names what an adapter gives: whether it can ask, the map of its tool names to the tool kinds, the files that it protects, its guide file, and how it sets up and takes away its hooks.
- [x] E16-T02-C2: The registry in `src/adapters` lists the adapters by name, and a name that is not in it is refused with the names that exist.
- [x] E16-T02-C3: The core turns an ask into a block with the reason when the adapter cannot ask, and this is tested once, in the core, with a test adapter that cannot ask.
- [x] E16-T02-C4: The protected files that the core uses are the union over every registered adapter, tested with two test adapters.
Out of scope: the mark of the agent and the model, any real adapter
Documents: docs/architecture/adr (the record of T01)

## T03 agent-mark
status: completed | issue: github#237 | branch: feature/E16-T03-agent-mark | pr: #238 (40e1057) | depends: T02
Goal: Whether an agent started a command, and with which model, is asked of the adapters, and the steps of the developer stay refused to an agent that sets no mark.
- [x] E16-T03-C1: Decision record 0007 is rewritten for any tool: what an adapter must give (a mark, or another way to tell), where the model name comes from, and what holds for a tool that sets no mark (terminal only, a token from the adapter, or both); the record names the choice and why.
- [x] E16-T03-C2: `agent::is_running()` asks the registered adapters, and a command counts as the agent's when the mark of any registered adapter is on it (the union over every adapter); the nine places that use it (`epic accept`, `task finish` approval, `rights grant`, the AI tag of `epic start`, `epic close`, `task finish` and `sync push`, `secrets`, the git hook) keep their behaviour with the mark of Claude Code.
- [x] E16-T03-C3: With the variable of Claude Code removed, the steps that only the developer may run are refused when no terminal is there, as before; with a test adapter that sets no mark, the same steps stay refused to its commands under the rule that the record names.
- [x] E16-T03-C4: The session and the model name are read out of the event by the adapter of the tool, and the hook records them as before; the core does not read them. What the git hook does not do with the record yet (compare the tag of a commit with it, refuse a commit when no model is recorded) is written down as a debt in `docs/plan/debts.md`.
Out of scope: marks and model sources of Codex and OpenCode (E17)
Documents: docs/architecture/adr/0007-mark-of-the-agent.md

## T04 claude-adapter
status: completed | issue: github#239 | branch: feature/E16-T04-claude-adapter | pr: #240 (6671ec1) | depends: T02, T03
Goal: Everything that is specific to Claude Code is in one adapter, and the behaviour does not change.
- [x] E16-T04-C1: The reading of the JSON that Claude Code sends and the writing of its answers (`hookSpecificOutput`, `permissionDecision`, `additionalContext`), the tool names (`Bash`, `Edit`, `Write`, `MultiEdit`, `NotebookEdit`, `Task`, `Agent`) and the model file for the session are in the Claude Code adapter in `src/adapters`; `src/cli/hook` only asks the registry.
- [x] E16-T04-C2: `.claude/settings.json` (also `settings.local.json`), `CLAUDE.md`, the event table of the hooks, `$CLAUDE_PROJECT_DIR` and the check of the Claude Code version are in the adapter; `core/agent_hooks.rs`, `core/edits.rs`, `core/kit.rs` and `core/checks.rs` name none of them and get them from the contract.
- [x] E16-T04-C3: The functional tests of the Claude hooks (`claude_hooks`, `hook_tool`, `hook_edit`, `hook_secrets`, `hook_message`, `hook_events`, `hook_bypass`, `init_existing`) pass without a change of their expectations.
- [x] E16-T04-C4: The command `devflow setup claude` and its `--remove` write and take away exactly the entries that they did before.
Out of scope: other tools, the names of the commands
Documents: docs/commands.md, docs/architecture/adr/0006-code-structure.md

## T05 setup-by-agent
status: completed | issue: github#241 | branch: feature/E16-T05-setup-by-agent | pr: #242 (1824220) | depends: T04
Goal: `setup`, `setup check` and `status` know the agents only through the registry.
- [x] E16-T05-C1: `devflow setup <agent> [--remove]` runs the setup of the adapter with that name; `devflow help` lists the names from the registry; an unknown name is refused with the names that exist.
- [x] E16-T05-C2: `devflow setup check` reports each registered adapter in its own part (hooks, version, what is missing), and the part of Claude Code says what it said before.
- [x] E16-T05-C3: `devflow status` says for every registered adapter whether its hooks are in place and, when none is, that the rights are enforced in no tool.
- [x] E16-T05-C4: `init` and `migrate kit` take the set of adapters to set up from the registry and keep their present result for a project that uses Claude Code.
Out of scope: choosing the agent in `init` (E17-T03)
Documents: docs/commands.md (`setup`, `status`)

## T06 contract-tests
status: completed | issue: github#243 | branch: feature/E16-T06-contract-tests | pr: #244 (8ebaba4) | depends: T05
Goal: The border of the core is guarded by tests, and a new tool can be added with them.
- [x] E16-T06-C1: An architecture test fails when a file under `src/core` names an agent tool, one of its files, one of its variables or one of its tools; the names come from the registry and from a short list in the test.
- [x] E16-T06-C2: Contract tests run the same sequence of events through the Claude Code adapter and through a test adapter and expect the same decisions for allow, ask, block, the protected files and the sub-agent ban.
- [x] E16-T06-C3: A short guide, `docs/agent-adapters.md`, lists what a new adapter has to give and the steps to add one; the test adapter of C2 is its example.
- [x] E16-T06-C4 [manual]: The developer saw `scripts/test-macos.sh` and `scripts/test-linux.sh` green on the final code of the epic.
Out of scope: real adapters other than Claude Code
Documents: docs/agent-adapters.md (new), docs/coding-standards.md (no change: the rule that the core names no tool is kept by a test and written in decision record 0009)
