# E25 release-path: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-29. It is a second look, not proof.

Reviewed code: d91db13c7b94413b732ea598c41d0404d5784eff

- fixed: release ship with here could upload packages that a run of the host, still building from an earlier ship, would replace when it ended; T09 refuses it while that run builds
- debt: The conflict message of release finish names 'a fix epic (E13)', which is an epic of this repository and says nothing to other projects; E29 takes it up
