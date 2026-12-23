# E21 release-version: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: a5f4b3577ddccf7eb0198ad7195a696c577a1044

- debt: The version check in release ship (and in fix ship through full_qa) has no test of its own, because ship needs the developer's terminal; the same check is proven in release verify.
