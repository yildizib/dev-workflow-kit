# E15 install-page: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-23. It is a second look, not proof.

Reviewed code: 096be448e95e95535ebf4208f0a5d5b06d928d3d

- debt: install.sh and the packages were only run against a local release folder, never against a real GitHub release: the first real use is the release 0.2.0, whose linux_x64 package is built in Docker by scripts/build-package.sh
- debt: The page of gh-pages (PR 303) is already published, but its install line has no package to fetch until release 0.2.0 is shipped
- debt: install.sh resolves the latest version by the redirect of github.com/.../releases/latest and takes any later release, also one that is not for this platform; no signature of the packages, only their checksum
