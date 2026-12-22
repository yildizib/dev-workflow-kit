# E12 debts: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-22. It is a second look, not proof.

Reviewed code: 640b9ed0216bd5f2550e5a83c86be90b46789e2c

- debt: devflow status cuts the fingerprint of the last verify result with a byte slice (note[..12]); a result file with a multi-byte character there would stop status with a panic
- debt: epic cancel: after the record is pushed, a branch that cannot be deleted is reported and kept and the rest goes on; only the order of the remote deletes was fixed in E12
