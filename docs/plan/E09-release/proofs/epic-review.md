# E09 release: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: 30ea05c424833521ff14ab5dbb98c2e209ec9557

- debt: release ship and release finish were tested only with a stand-in gh; no real GitHub run exists yet. The first real release is the first real test.
- debt: release ship merges, tags and pushes before it builds the packages; a failed build leaves a tag without a published release, and the same command goes on. A release that was already published would make gh fail on the duplicate.
- debt: The YAML key rule of .devflow/config.yml now allows digits after the first sign (needed for macos_arm64 and linux_x64); it is a small widening outside the release commands.
- fixed: A failed package build no longer leaves a tag without a release in the usual case: ship tries the packages before anything outward (T08), and sets the tag only if the merge holds the content of the release.
- debt: The rebuild of the packages from the tag, after the tag is set, can still fail; the same command goes on. A release that was already published would make gh fail on the duplicate.
