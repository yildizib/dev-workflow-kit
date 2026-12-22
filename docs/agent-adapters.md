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
| `hooks_file`, `add_hooks`, `remove_hooks`, `missing_hooks`, `hook_events` | where the hooks of devflow live in the tool, and how they are added, taken away and checked. A file that is not understood is refused and never overwritten |
| `version_line` | what is said of the version of the tool, when it has a rule for it |

## How to add one

1. Write `src/adapters/agents/<name>.rs` with a struct that fills the trait. Keep everything of the tool there: its JSON or text, its tool names, its settings file, its version check.
2. List it in `all_adapters` in `src/adapters/agents.rs`. That is the only line outside the adapter. `devflow setup <name>`, `setup check`, `status` and `help` find it from the registry.
3. Prove the mark: run the tool in a real session and check that a command of the agent carries the mark, or, for a tool without a mark, that its commands do not come from an interactive terminal (a `[manual]` criterion).
4. Run the contract tests (`tests/functional/adapter_contract.rs`) with the new adapter in the list of tools: the same events must give the same decisions as for Claude Code. `Plain` in that file is the smallest adapter there is, and the example to copy.
5. Run `cargo test --test architecture`: no file of `src/core` may name the tool, its files, its variables or its tools.
