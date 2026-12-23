# E15 install-page

Status: accepted (2026-12-23)

Issue: github#296

Goal: Someone who installs devflow for the first time pastes one line into the terminal, and devflow is installed, also on a Mac where Gatekeeper blocks a program from a browser.

Out of scope: `update` of an installed devflow (E10)

## Epic criteria

- devflow describes its own package, so `devflow release package` builds one archive for macOS arm64 and one for Linux x64, each with its checksum.
- One line, `curl -fsSL <address>/install.sh | sh`, installs devflow on macOS arm64 and Linux x64, checks the package against its checksum before it keeps anything, and stops with a clear message on a platform it does not support.
- The same line stands in `README.md`, in a part below what devflow is and solves, and on the page of `gh-pages`, whose design stays: an Install part below "Why it exists", with its own entry in the menu, and a status part that is right for 0.2.0.

## Decisions

- The script is `install.sh` at the root of the repository and is POSIX `sh`. It takes the latest GitHub release, so it needs no version from the user. The line points to the file on `main`.
- The program goes to `~/.devflow/bin/devflow`, and a link to it is made in `~/.local/bin`. The script says when `~/.local/bin` is not on the `PATH`; it never edits a shell profile.
- A program fetched by `curl` carries no quarantine mark, so Gatekeeper does not block it. The script also removes the mark with `xattr` when one is there, so a package that came by a browser works too.
- `DEVFLOW_HOME` and `DEVFLOW_RELEASE_URL` change the place and the source, so the tests install from a folder with no network. Nothing else is read from the environment.
- `gh-pages` is never changed without asking the developer: the page is changed in a copy outside the repository and shown first, and only the page of `gh-pages` holds it, no copy lies in the repository.
- The first real use is the release 0.2.0 itself. Until it is shipped, the line has no package to fetch; the tests use a stand-in release folder.

## Change log

- 2026-12-23: T03: The developer wants gh-pages to keep its design and get an Install part, a menu entry and a current status; README gets Install below what devflow solves
