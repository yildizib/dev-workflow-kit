# E17 agent-adapters: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E17-T01-C2 [epic]: ..., and one
that no test can prove E17-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E17-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 codex-adapter
status: completed | issue: github#247 | branch: feature/E17-T01-codex-adapter | pr: #248 (a36c523) | depends: none
Goal: Codex is held to the rights, proofs and bans of devflow through an adapter.
- [x] E17-T01-C1: The adapter reads the events of Codex and writes its answers in the format that the Codex of the day documents; where the model name comes from, and whether the hooks of a project need the trust of the developer, is checked against that version first and written in the guide for adapters.
- [x] E17-T01-C2: `devflow setup codex` writes the hooks of devflow into `.codex/hooks.json` beside what is there, and `--remove` takes only them out; a second run changes nothing, and a file that is not understood is refused.
- [x] E17-T01-C3: Codex cannot ask, so every ask is a block with the reason; the contract tests of E16 run the same events through the Codex adapter and expect the same decisions as for Claude Code.
- [x] E17-T01-C4: `devflow setup check` and `devflow status` report the hooks of Codex, and say that the developer must review and trust them and that the end of a session has a short timeout.
Out of scope: OpenCode, a real session
Documents: docs/agent-adapters.md, docs/commands.md (`setup`)

## T02 opencode-adapter
status: completed | issue: github#249 | branch: feature/E17-T02-opencode-adapter | pr: #250 (8addbd3) | depends: T01
Goal: OpenCode is held to the rights, proofs and bans of devflow through an adapter.
- [x] E17-T02-C1: `devflow setup opencode` writes one fixed plugin file in `.opencode/plugins/` that hands the events before and after a tool to `devflow hook`, and `--remove` takes it away; a second run changes nothing, and a file there that devflow did not write is refused. OpenCode 2 has no event for a stop or for the start and end of a session, so the guide says what is not held there.
- [x] E17-T02-C2: The adapter reads the events of the plugin and writes its answers, with the session and the model name of the OpenCode of the day; a block stops the tool call with the reason.
- [x] E17-T02-C3: What OpenCode asks or allows stays with the `permissions` rules of the developer, which devflow does not write; the plugin only blocks, so an ask is a block with the reason, and the files that could switch the plugin off (`opencode.json`, `opencode.jsonc`, the plugin file) are protected from the hand of the agent.
- [x] E17-T02-C4: The contract tests run the same events through the OpenCode adapter and expect the same decisions as for Claude Code; `setup check` and `status` report its hooks.
Out of scope: Codex, a real session
Documents: docs/agent-adapters.md, docs/commands.md (`setup`)

## T03 init-chooses-agent
status: completed | issue: github#251 | branch: feature/E17-T03-init-chooses-agent | pr: #252 (44ec319) | depends: T02
Goal: A new project, or one that joins devflow, gets the agent tools that the developer works with.
- [x] E17-T03-C1: `init` takes the tools to set up from the developer (`--agent` or the question in the terminal), refuses a name that the registry does not know, and writes the guide file and the hooks of each chosen tool; `migrate kit` does the same when it comes with E10.
- [x] E17-T03-C2: Without a choice, a project that uses Claude Code gets what it got before.
Out of scope: changing the tools of a project that is set up (`setup <agent>` does that)
Documents: docs/commands.md (`init`)

## T04 real-sessions
status: completed | issue: github#253 | branch: feature/E17-T04-real-sessions | pr: #254 (fb845ad) | depends: T03
Goal: The adapters are proven in a real session of each tool, not only in tests.
- [x] E17-T04-C1 [manual]: In a real session of Codex, a write on the guide file and a push to `main` are denied, and a step that only the developer may run is refused to the agent.
- [x] E17-T04-C2 [manual]: The same in a real session of OpenCode.
- [x] E17-T04-C3 [manual]: In each tool, a right that the developer granted passes without a question.
- [x] E17-T04-C4 [manual]: In each tool, the commands of the agent do not come from an interactive terminal; `setup check` warns when that is not shown.
Out of scope: further agent tools
Documents: docs/agent-adapters.md, docs/architecture/adr/0007-mark-of-the-agent.md

