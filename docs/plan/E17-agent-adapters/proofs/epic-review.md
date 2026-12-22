# E17 agent-adapters: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-22. It is a second look, not proof.

Reviewed code: d54bb0d2f54b657daa683fdedf40f2679febc11d

- debt: The real sessions were tried with 'opencode run' and 'codex exec', not in the TUIs; the commands of the agent may differ there. Codex hooks were run with --dangerously-bypass-hook-trust, the normal trust step in /hooks was not tried.
