# E08 epic-close: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-22. It is a second look, not proof.

Reviewed code: 13877858b9fe048b548318e9271a1a5c104a45ec

- debt: epic verify runs in the foreground; the product document says it runs in the background, so the agent starts it in the background of the terminal
- debt: the write commands of gh that epic close and epic cancel use (pr merge --merge, issue close --reason not planned) were tried with a stand-in only, not against GitHub
- debt: epic cancel records the cancellation but does not make the docs branch that carries the plan folder to develop, nor delete the branches; it names both as the next step
