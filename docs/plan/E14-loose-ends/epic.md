# E14 loose-ends

Status: accepted (2026-12-22)

Issue: github#256

Goal: Two small leftovers are closed: the isolated macOS test leaves nothing behind, and the hooks of Claude Code are proven in a real session.

Out of scope: new commands

## Epic criteria

- `scripts/test-macos.sh` leaves nothing of its own behind, its tmux socket file included.
- The hooks of Claude Code are shown in a real session: two denials hold.

## Decisions

- The sentence of the product document that names Claude Code as the only supported agent is corrected in the task that touches the agent documents (T02): Codex and OpenCode are adapters since E17.
- Real sessions are tried without a TUI where the tool allows it, as in E17, and the report says so.

## Change log
