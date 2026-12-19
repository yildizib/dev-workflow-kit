# dev-workflow-kit

**English** | [Türkçe](#türkçe)

One development workflow for a solo developer who has no CI/CD server and runs everything on their own laptop: **issue → branch → PR → tests → evidence → close.** AI coding assistants (Claude Code, Codex, OpenCode) read these files and follow the same rules.

## Why this exists

It tries to solve three problems:

1. **Quality without slowing down.** Heavy tests do not run on every change. They run once per epic, on a frozen copy, in the background, so you never wait for them.
2. **Evidence for "done".** Acceptance criteria carry IDs (`E01-C1`). The evidence table is filled by the test run, not by the assistant or by hand. For criteria that cannot be tested automatically, the script asks you yes/no and records your answer with a date.
3. **Rules that are actually followed.** Research shows AI coding agents skip roughly half of written process rules. So the rules are enforced with git hooks, a Claude Code guard and an audit script instead of only being written down.

## What is inside

| Part | Where |
|---|---|
| Entry file for AI assistants and developers | `AGENTS.md` (`CLAUDE.md` just imports it) |
| Directives | `docs/`: git workflow, planning and tracking, issue writing, session handoff, QA standard, test structure, bug fixing, security, ADRs |
| Installable skill (`/devflow init`, `update`, `gate`) | `skills/devflow/`, installer: `install-skill.sh` (Claude Code, Codex, OpenCode); epic QA gate directive: `docs/qa/epic-qa-gate.md` |
| Scripts | `scripts/`: quick layer, full QA on a frozen copy, evidence and audit (`verify.py`), git hooks, post-merge cleanup |
| Templates | `plan/_templates/`, `.github/` issue and PR templates |
| Claude Code guard | `.claude/settings.json` (asks before push/PR/issue/tag, blocks `--no-verify` and force push) |

## How it works in short

- **Every change:** format, static check, unused imports, impacted modules, unit and mocked tests (seconds).
- **Sub-task done:** contract test plus affected-area tests.
- **Epic done:** the code is tagged and frozen in a git worktree, full QA runs in the background (tagged scenarios, smoke set, integration, screens, coverage threshold, secret and dependency scans). The script binds test results to criteria IDs and writes the verification table. Closing the epic goes through `scripts/verify.py close <epic>`; a red or empty row blocks it.
- **After merge:** `scripts/cleanup.sh` lists known temporary branches, worktrees, files and images; it deletes only after you approve.
- **Single agent:** one agent does all the work and switches roles; in Claude Code a hook stops sub-agents and warns you.
- Pushes, PRs, issues, tags and releases need the user's explicit approval. The user can grant opening and closing issues, opening and merging PRs into `develop`, and cleanup to the agent (`scripts/grants.py`); the guard still asks when the proof is missing.

## Quick start

Install the `devflow` skill once (it bundles the kit), then use it in any project:

```
./install-skill.sh                 # once, from this repository
# then, in your AI tool, inside a project:
/devflow init                      # add the skeleton, install git hooks, fill qa.conf and docs/project-profile.md
/devflow update                    # later: bring the project up to the installed kit version (dry run first)
/devflow permissions               # show what the agent may do without asking, and how to change it
/devflow gate                      # run the layered QA / epic closing gate
```

Without an AI tool: `./install-skill.sh --init ~/my-project`, then fill `scripts/qa.conf` and `docs/project-profile.md`. Check the plan with `python3 scripts/verify.py audit`.

`init` scans the project (CI, build files, linter and test configuration) and fills `scripts/qa.conf` with the commands it finds, tries them and shows you the result. Steps the project has no tool for stay empty; a configuration without any test command never counts as green.

`update` replaces kit files you have not changed, adds new ones, removes unchanged ones the kit dropped, and writes `<file>.new` for files you changed. It never touches the files that belong to your project: `scripts/qa.conf`, `docs/project-profile.md`, `plan/epics/`, `plan/STATUS.md` and `logs/` (the plan README and the templates under `plan/` are kit files and are updated). The state is kept in `.devflow/` (commit it).

See the sections below for install options and commands.

## Status (honest note)

The mechanical parts (scripts, evidence generation, hooks) were tested on small throw-away projects. In a 20-iteration trial on a toy project, 11 of 11 seeded bugs were caught; that is not proof for a real project. The `gh`/`glab` commands were written from documentation, and the mobile section and the tools actually loading the skill have not been tried. The real test is running a few epics on a real project.

This repository does not run its own gate yet: its `scripts/qa.conf` is empty on purpose, because the file is copied into projects. The receipt check and the full QA are therefore exercised only in temporary test projects (`tests/`).

The audit gate looks only at traces in files. It answers "were our rules applied", not "is the software correct".

## Prerequisites

`git`, `bash`, `python3` (standard library only) and your provider's CLI: `gh` for GitHub, `glab` for GitLab.

## Skill installation

```
./install-skill.sh                         # user level: Claude Code, Codex and OpenCode
./install-skill.sh -t claude               # Claude Code only
./install-skill.sh -t codex,opencode       # several targets
./install-skill.sh -s project -p ~/project # into one project
./install-skill.sh --link                  # symlink instead of copy
./install-skill.sh --uninstall             # remove
./install-skill.sh --dry-run               # show what would happen
```

| Tool | User level | Project level |
|---|---|---|
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |
| Codex | `~/.agents/skills/` | `.agents/skills/` |
| OpenCode | `~/.config/opencode/skills/` | `.opencode/skills/` |

Override with `CLAUDE_SKILLS_DIR`, `CODEX_SKILLS_DIR`, `OPENCODE_SKILLS_DIR` if a tool changes its path. Restart the tool after installing.

## Evidence and audit

```
python3 scripts/verify.py audit           # audit plan files (session start)
python3 scripts/verify.py close E01         # epic closing gate
python3 scripts/verify.py approve E01-C3 yes   # record your manual yes/no answer
scripts/quick.sh                             # quick layer, every change; a green run leaves the receipt that pre-commit checks
scripts/full_qa.sh --freeze E01              # full QA on a frozen copy; result in logs/qa/E01.md
```

Criteria carry IDs (`E01-C1`) and the proving test carries the ID in its name (`test_E01_C1_...`). Tests emit JUnit XML (`JUNIT_GLOB` in `scripts/qa.conf`); full QA fills the verification table from it.

## Developing the kit

```
python3 -m unittest discover -s tests   # tests of the kit's own scripts, in temporary directories
```

Bump `VERSION` in every PR that changes a file the kit ships to projects: MINOR for new behavior, PATCH for fixes. `/devflow update` shows the installed and the kit version, so the number is how projects notice a change.

## Language rule

Conversation may be in your language, but everything written to the repo is English: commit messages, PR and issue text, `.md` files, code comments.

---

## Türkçe

**dev-workflow-kit**, CI/CD sunucusu olmayan ve her şeyi kendi dizüstü bilgisayarında çalıştıran tek kişilik bir geliştirici için tek bir çalışma düzenidir: **issue → dal → PR → test → kanıt → kapanış.** Yapay zekâ asistanları (Claude Code, Codex, OpenCode) bu dosyaları okuyarak aynı kurallarla çalışır. Giriş dosyası `AGENTS.md`; ayrıntılar `docs/` altındadır.

Üç problemi çözmeye çalışır:

1. **Yavaşlamadan kalite.** Ağır testler her değişiklikte değil, epik sonunda dondurulmuş kopyada arka planda koşar.
2. **"Bitti" demenin kanıtı.** Kabul kriterleri kimlik taşır (`E01-C1`); kanıt tablosunu asistan değil test koşusu doldurur. Otomatik test edilemeyen kriterler için betik sana evet/hayır sorar.
3. **Kuralların gerçekten uygulanması.** Kurallar yalnızca yazılı bırakılmaz; git hook'ları, Claude Code koruması ve denetim betiğiyle zorlanır.

**İçerik:** yönergeler (`docs/`), giriş dosyası (`AGENTS.md`), kurulabilir skill (`skills/devflow`; `/devflow init`, `update`, `gate`), betikler (`scripts/`), plan ve GitHub şablonları, Claude Code koruması (`.claude/settings.json`).

**Hızlı başlangıç:** `./install-skill.sh` ile skill bir kez kurulur; sonra her projede `/devflow init` iskeleti ekler, git hook'larını açar ve `qa.conf` ile "Proje profili"ni doldurur. `/devflow update` projeyi kurulu kit sürümüne getirir: değiştirmediğin dosyaları yeniler, değiştirdiklerin için `<dosya>.new` yazar. `/devflow permissions` ajanın hangi adımları sormadan yapabileceğini gösterir; yetkiyi yalnızca sen, kendi terminalinde verirsin. Ayrıntı için yukarıdaki *Quick start* bölümüne bak.

**Durum (dürüst not):** Mekanik parçalar küçük deneme projelerinde sınandı; 20 iterasyonluk denemede tohumlanmış 11 hatanın 11'i yakalandı, ancak bu bir oyuncak proje olduğundan gerçek projeyi kanıtlamaz. `gh`/`glab` komutları belgelerden yazıldı; mobil bölümü ve araçların skill'i gerçekten yüklemesi denenmedi. Denetim kapısı yalnızca dosyalardaki izlere bakar: "yazdığımız kurallar uygulandı mı" sorusunu cevaplar, "yazılım doğru mu" sorusunu değil.

**Tek ajan kuralı:** Bütün işi tek ajan yapar, gerekirse rol değiştirir (planlayan, geliştiren, gözden geçiren, QA). Alt ajan açılmaz; Claude Code'da bir hook bunu durdurur ve uyarı gösterir.

**Dil kuralı:** Konuşma kendi dilinde olabilir; ama commit mesajları, PR/issue metinleri, `.md` dosyaları ve kod yorumları dahil repoya yazılan her şey İngilizcedir.
