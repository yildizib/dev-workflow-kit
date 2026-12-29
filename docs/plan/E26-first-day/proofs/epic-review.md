# E26 first-day: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-29. It is a second look, not proof.

Reviewed code: 21b153947395d3f8f7f9b4c916222e9fa2af17ee

- fixed: When raising the version of a hotfix failed, the message lost the line about its issue
- fixed: When the changes of a failed raise command could not be taken back, that error hid the first reason
- fixed: Messages of the new commands did not say how a command failed, which host was set up or what the next step is
