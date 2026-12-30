# Agent adapters

devflow works with the agent tool of the developer through an **adapter**: one small piece of code for each tool. The rules of devflow (`src/core`) know no tool by name; they know the contract below. A test keeps it so (`tests/architecture/agent_names.rs`). The reasons are in decision records 0007 (the mark of the agent) and 0009 (the neutral format and the contract).

## What an adapter has to give

An adapter fills the trait `Adapter` in `src/core/adapter.rs`. The trait has no file and no process in its signature; whatever reads the environment or writes a file is the business of the adapter.

| Method | What it tells devflow |
|---|---|
| `name`, `display_name` | the word in `devflow setup <name>`, and the name of the tool in a sentence |
| `can_ask` | whether the tool can ask the developer. A tool that cannot has every ask turned into a block |
| `mark` | the variable of the environment that the tool sets for every command it starts, or `None`. Without a mark only the terminal tells the agent from the developer, and the AI tag and the secret review cannot be forced there |
| `who` | the session and the model that an event names |
| `read` | the text of an event, read into the words of devflow: the folder, who, and the request (a shell command, a change of a file, another agent, a harmless tool, or an unknown one) |
| `decision_text`, `context_text`, `hold_back_text` | the answers of the tool's format: before a tool runs, text for the agent, and holding the agent back from stopping |
| `kind_of` | the kind of a tool, by the name that the tool gives it |
| `protected_files` | the files that the hand of the agent never changes (the hooks file, the guide). devflow protects the union over every adapter |
| `guide_file` | the guide that the tool reads, when it has one of its own |
| `session_variable` | the variable that holds the session of the tool in its commands; with it the git hook compares the tag of a commit with the model recorded for the session. A tool without one is not compared |
| `ignored_files` | the files of the tool that belong to one machine; `.gitignore` names them, and the kit names none |
| `hooks_file`, `add_hooks`, `remove_hooks`, `missing_hooks`, `hook_events` | where the hooks of devflow live in the tool, and how they are added, taken away and checked. A file that is not understood is refused and never overwritten |
| `version_line` | what is said of the version of the tool, when it has a rule for it |
| `terminal_proof` | what a real session showed about the commands of a tool with no mark: that they do not come from an interactive terminal. `setup check` prints it, or a warning when it is `None` (the default) |
| `hooks_note` | what the developer must know once the hooks are set up, when the tool does not run them at once (a review, a trust); `status` says it. The default is nothing |

## The mark of an approval

The commands that record an approval (`product check`, `plan check`, `plan change`, `epic start`, `epic update` and `epic cancel` with `--approved`) run for an agent only with a **mark of approval**. No adapter has to write it: the hook of a tool that `can_ask` leaves it when it asks the developer for that command, and the command that follows finds it. The mark is for the same words, the same reason, the same content of the documents and a short time. A success uses it up; a command that stopped half way keeps it, so its second run is not asked again while the content is the same. After a no the hook asks again.

A tool that cannot ask (Codex, OpenCode) has the ask turned into a block, so it leaves no mark and the command is refused with the advice to run it in a terminal. An approval command that stands as a check or in `run:` is still asked, so the question reaches the developer.

## How to add one

1. Write `src/adapters/agents/<name>.rs` with a struct that fills the trait. Keep everything of the tool there: its JSON or text, its tool names, its settings file, its version check.
2. List it in `all_adapters` in `src/adapters/agents.rs`. That is the only line outside the adapter. `devflow setup <name>`, `setup check`, `status` and `help` find it from the registry.
3. Prove the mark: run the tool in a real session and check that a command of the agent carries the mark, or, for a tool without a mark, that its commands do not come from an interactive terminal (a `[manual]` criterion).
4. Run the contract tests (`tests/functional/adapter_contract.rs`) with the new adapter in the list of tools: the same events must give the same decisions as for Claude Code. `Plain` in that file is the smallest adapter there is, and the example to copy.
5. Run `cargo test --test architecture`: no file of `src/core` may name the tool, its files, its variables or its tools.

## The adapters so far

### Claude Code

Events as JSON on the standard input, answers as JSON on the standard output (`hookSpecificOutput.permissionDecision` is `allow`, `ask` or `deny`). Hooks in `.claude/settings.json`; the program is found by `$CLAUDE_PROJECT_DIR`. It can ask, and it sets the mark `CLAUDE_CODE_CHILD_SESSION`. The model comes in the event (`model`) from Claude Code 2.1.345 on.

### Codex

Checked on 2026-12-22 against the hooks page of Codex (`learn.chatgpt.com/docs/hooks`); both the page and the tool change, so check it again when something does not work.

- **Where the hooks live.** `.codex/hooks.json` of a project (or `[hooks]` in `.codex/config.toml`). `setup codex` writes the file; both are protected files.
- **Trust.** The hooks of a project are not managed hooks: the developer reviews and trusts them in `/hooks`, Codex records the hash, and a changed hook needs a new review. Until then they do not run, so the rights are not enforced. `status` and `setup check` say it.
- **Events and answers.** The common fields are those of Claude Code: `session_id`, `cwd`, `hook_event_name`, `tool_name`, `tool_input`. Codex adds `turn_id`. The answers have the same shape (`permissionDecision: "deny"`, `additionalContext`, `{"decision":"block"}` for `Stop`), so the adapter shares the code of Claude Code (`json_hooks`).
- **Where the model comes from.** The event names it (`model`, a Codex extension of the common fields). An event without it names nobody, and the hook asks, which is a block.
- **Tools.** `Bash` is a shell command (`tool_input.command`); `apply_patch` is a change of files (`tool_input.command` holds the patch, which may name several files, and the hook judges each: the strictest answer holds); `spawn_agent` and `Agent` start another agent; `update_plan` only organizes. A tool that the adapter does not know is asked, and so blocked. A move in a patch, and a hunk that only adds, cannot be placed, so they are asked too. Hosted tools such as web search have no hooks.
- **No ask.** `permissionDecision: "ask"` is not supported: Codex reports the hook as failed and runs the tool. So every ask is turned into a deny. An allow is no answer at all, because Codex documents `allow` only with a rewritten input.
- **No mark.** Codex sets no variable for the commands it starts. The steps that only the developer may run rest on the terminal alone (decision record 0007); a real session has to show that they hold (E17-T04).
- **Fails open.** An error, a timeout or an unreadable answer of a hook lets the tool run. The hook of the end of a session has a short timeout in the examples of Codex.
- **The hook knows its tool.** The command that `setup codex` writes ends with `codex`: `devflow hook pre-tool-use codex`. Without a name the hook reads the events of Claude Code.

### OpenCode

Checked on 2026-12-22 against OpenCode 2.6.6 (`opencode.ai/docs/build/plugins`, and the types of `@opencode/plugin` 2.4.2 on this machine). OpenCode 1 has another plugin API (`server()` that returns `tool.execute.before`) and another permission block (`permission`); the adapter does not support it.

- **No hook command.** A hook of OpenCode is not a program but a plugin: a JS or TS module. `setup opencode` writes one fixed plugin file, `.opencode/plugins/devflow.js` (the same text in every project, kept in the source of the adapter), which OpenCode loads by itself. It has no import, so it needs no package.
- **What the plugin does.** `ctx.tool.hook("execute.before")` builds an event like those of Claude Code (`session_id`, `model`, `cwd`, `tool_name`, `tool_input`), runs `devflow hook pre-tool-use opencode` and throws the reason when the answer is a deny: the tool call does not happen and the model sees the reason. `ctx.tool.hook("execute.after")` runs `post-tool-use` for a shell command and drops the answer.
- **Where the model comes from.** The event of a tool has no model; the plugin keeps the model of each session from `ctx.session.hook("context")` and sends it as `model` (the id without the provider).
- **Tools.** `shell` is a shell command (`command`); `edit` and `write` are changes of a file (`path`, and `oldString`, `newString`, `replaceAll` or `content`); `subagent` starts another agent; `read`, `glob`, `grep`, `list`, `webfetch`, `websearch`, `question`, `skill`, `todowrite`, `todoread` and `lsp` only look or organize. Any other tool, MCP tools among them, is not known to the adapter: it is asked, and so blocked. A developer who wants an MCP tool uses it in a tool that can ask.
- **No ask.** The plugin can only throw, so every ask is a block with the reason. What OpenCode itself asks or allows is decided by the `permissions` rules of the developer in `opencode.json` (`action`, `resource`, `effect`); devflow does not write them. An allow of devflow is no answer, so the call goes on to the rules of OpenCode.
- **What is not held.** OpenCode 2 has no hook for a stop or for the start and end of a session: the proof of a task is not asked when the agent stops, and `session start` and `session stop` are not run. `status` and `setup check` say so.
- **Protected files.** The plugin file and `opencode.json(c)` (in the root and in `.opencode/`): a plugin entry such as `-devflow` could switch the plugin off.
- **No mark, and fails open.** OpenCode sets no variable for the commands it starts (decision record 0007); a real session has to show that the steps of the developer hold (E17-T04). When the program of devflow is missing or fails, the tool call goes on, as it does in the other tools.

