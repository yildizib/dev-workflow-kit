# E15 install-page: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E15-T01-C2 [epic]: ..., and one
that no test can prove E15-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E15-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 package-description
status: completed | issue: github#297 | branch: feature/E15-T01-package-description | pr: #298 (b66ba5d) | depends: none
Goal: The package of devflow itself is described, so a release builds it for both platforms.
- [x] E15-T01-C1: `.devflow/config.yml` has a `package:` with the name `devflow`, the file `target/release/devflow` and a build command for `macos_arm64` and `linux_x64`; `devflow setup check` reports it complete.
- [x] E15-T01-C2: `devflow release package` on a project with this description writes `devflow-<version>-<target>.tar.gz` and its `.sha256`, and the archive holds the single file `devflow` at its root.
Out of scope: the install script (T02), signing the packages
Documents: docs/commands.md (`release package`: the name and the layout of the archive)

## T02 install-script
status: completed | issue: github#299 | branch: feature/E15-T02-install-script | pr: #300 (38977ad) | depends: T01
Goal: `install.sh` installs devflow from the packages of a release, or stops without changing anything.
- [x] E15-T02-C1: On macOS arm64 and Linux x64 the script takes the package of the platform and its `.sha256` from the release, checks them, unpacks `devflow` into `~/.devflow/bin`, links it into `~/.local/bin`, and says so; running it again replaces the program and does not fail.
- [x] E15-T02-C2: A package whose checksum does not match, a missing package, and a platform that is not supported (another system or another processor) each stop the script with a message that names the cause, and leave `~/.devflow` and `~/.local/bin` as they were.
- [x] E15-T02-C3: When `~/.local/bin` is not on the `PATH` the script says what to add and changes no file of the shell; on macOS it removes the quarantine mark from the program when there is one.
Out of scope: `update` (E10), Windows, a package manager
Documents: docs/commands.md (a part `install`)

## T03 install-line-and-page
status: completed | issue: github#301 | branch: feature/E15-T03-install-line-and-page | pr: #302 (1ef7e88) | depends: T02
Goal: The one line stands where a new person looks first.
- [x] E15-T03-C1: `README.md` has an Install part with the `curl -fsSL ... | sh` line for `install.sh` on `main` and the two platforms, below the part that says what devflow is and solves and above the part on how it works; its status note is right for 0.2.0.
- [x] E15-T03-C2 [manual]: The page of `gh-pages` keeps its design and has an Install part below "Why it exists" (the same line, a copy button, the two platforms, in English and in Turkish) with an Install entry in the menu, and its status part is right for 0.2.0; the developer has seen the page and agrees that it goes onto `gh-pages`, which nothing changed before.
Out of scope: a domain name, analytics, a documentation site
Documents: README.md
