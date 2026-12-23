# E10 update-and-migrate

Status: accepted (2026-12-23)

Issue: github#305

Goal: An existing project moves to a new devflow version or into devflow.

Out of scope: more agent tools

## Epic criteria

- `devflow update` brings the installed devflow to the newest release, checked against its checksum, and changes no project.
- `devflow migrate kit` renews the kit of a project that has devflow, on a `kit/` branch, and leaves its plan, documents, configuration and rights as they are.
- `devflow migrate all` shows what it would change in a project with an older layout or an old plan, writes nothing before the developer approves, and never deletes or overwrites an old plan file.
- An older devflow refuses a project that a newer one wrote.

## Decisions

- A version is fetched as `install.sh` does it: the latest release is the one that `releases/latest` of GitHub leads to, the package and its `.sha256` come by `curl`, and `shasum` or `sha256sum` checks them. `DEVFLOW_VERSION` and `DEVFLOW_RELEASE_URL` do the same as there, so the tests run with no network. There is no other source and no signature yet.
- `update` replaces only the program in the devflow home (`~/.devflow/bin`); a program that runs from somewhere else, such as a build in `target/`, is refused with the reason. The old program stays until the new one is checked and in place.
- The kit of a project carries the version of the program that wrote it in `.devflow/version`. A program older than that refuses `init` and `migrate` for the project, and says to run `devflow update`.
- `migrate kit` and the kit part of `migrate all` reuse what `init` writes, so a project made by `init` and one made by `migrate kit` have the same kit. Each works on a `kit/<topic>` branch from `develop`, and the developer merges its pull request.
- `migrate all` does the mechanical part: it surveys, moves the files of an older layout into the current one on a `docs/` branch, and writes frames. The plan of an old project is converted by the agent with the developer's approval, from what the old plan says and nothing else, and `devflow epic check` checks the result.
- The program has no skill of its own, so `update` has none to bring; the product document says so too.

## Change log

- 2026-12-23: T05: The first epic verify failed on coverage: a test of T01 left a profile file in its project. A fix needs a task of its own, as the epic branch takes no code.
