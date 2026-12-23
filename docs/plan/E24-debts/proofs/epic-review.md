# E24 debts: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: a0932d48b8c5063c57bb269ea08b04d368393da4

- debt: The pre-tool-use hook does not read a shell string that a command passes to sh -c or bash -c, so `sh -c 'git add . && DEVFLOW_COMMIT=1 git commit'` is not blocked (only a string that starts with the variable is, by chance); this holds for every rule of steps.rs, not only the mark of a commit
