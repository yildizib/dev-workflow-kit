# E09 release: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: d3f87da9254f377d03130a189bfec1ac86f6654c

- debt: release ship and release finish were tested only with a stand-in gh; no real GitHub run exists yet. The first real release is the first real test.
- debt: release ship merges, tags and pushes before it builds the packages; a failed build leaves a tag without a published release, and the same command goes on. A release that was already published would make gh fail on the duplicate.
- debt: The YAML key rule of .devflow/config.yml now allows digits after the first sign (needed for macos_arm64 and linux_x64); it is a small widening outside the release commands.
