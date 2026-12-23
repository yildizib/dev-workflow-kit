# E10 update-and-migrate: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: 2d7ac108f0e41d3b69cbc998093b9a1efaf7a2a7

- debt: update, migrate kit and migrate all have no run against a real GitHub release or a real old project; only stand-ins and fixtures
- debt: the old plan is converted by the agent with the developer's approval; migrate all --apply only moves files and writes the kit
- debt: the release package has no signature, only a checksum
- debt: migrate all --apply asks on standard input only and has no flag for a run without questions
