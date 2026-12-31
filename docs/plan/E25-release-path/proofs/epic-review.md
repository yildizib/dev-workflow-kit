# E25 release-path: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-29. It is a second look, not proof.

Reviewed code: 870663f9a34438df01413088d623cc5d32b353a9

- fixed: release ship with here could upload packages that a run of the host, still building from an earlier ship, would replace when it ended; T09 refuses it while that run builds
- debt: The conflict message of release finish names 'a fix epic (E13)', which is an epic of this repository and says nothing to other projects; E29 takes it up
- fixed: a devflow killed while it replaced a file left a temporary file that stopped every later epic verify; T10 gives the temporary file the number of its process
