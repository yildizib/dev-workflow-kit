<!-- devflow:start (written by devflow; the project part goes outside this block) -->
## devflow

This project is built with devflow, which checks every step.

- One agent: no sub-agents, no parallel agents.
- No commit or push to `main`, `develop` or `gh-pages`.
- Never claim a check passed without running it. Never write a proof by hand.
- No secrets in code, documents or messages.
- When a right is missing, ask the developer.
- Never edit the files of devflow by hand: `.devflow/version`, `.devflow/hooks/` and this part.

Commands: `devflow status` shows where the project stands, `devflow setup check` what is missing.

- Plan: `docs/plan/`
- Where the work stopped: `docs/session.md`, when it exists
- The command of every check: `.devflow/config.yml`
<!-- devflow:end -->
