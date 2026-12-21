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
| Directives | `.devflow/workflow/`, `.devflow/qa/`, `.devflow/security/`: git workflow, planning and tracking, issue writing, session handoff, QA standard, test structure, bug fixing, security, ADRs |
| Ideas and plans | `docs/brainstorm/` (discussions, first drafts) → `docs/plan/` (epics, sub-tasks, evidence) |
| The project's own facts | `docs/project-profile.md`, `docs/coding-standards.md` (filled from the existing code) |
| Installable skill (`/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`) | `docs/skills/devflow/`, installer: `docs/install-skill.sh` (Claude Code, Codex, OpenCode); epic QA gate directive: `.devflow/qa/epic-qa-gate.md` |
| Scripts | `.devflow/scripts/`: quick layer, full QA on a frozen copy, evidence and audit (`verify.py`), git hooks (with privacy scan and AI trail), post-merge cleanup |
| Templates | `.devflow/templates/`, `.github/` issue and PR templates |
| Claude Code guard | `.claude/settings.json` (asks before push/PR/issue/tag, blocks `--no-verify` and force push) |

**`.devflow/` is the kit, `docs/` is the project.** Guidelines, scripts, hooks, templates and the kit's settings (`qa.conf`) live in `.devflow/`; plans, drafts, decisions, standards and reports, which the project writes, live in `docs/`. Commit `.devflow/`: an ignored folder would be missing in every new worktree and clone, and with it the hooks and the guard. GitHub folds its diffs (`.gitattributes`). Only what tools look for in the root stays there: `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.github/`, `.gitignore` and `.gitattributes`. The kit's own README, tests, skill and installer are not copied into projects.

## How it works in short

- **Idea:** open questions are discussed in `docs/brainstorm/`; an agreed sketch becomes an epic with sub-tasks.

- **Every change:** format, static check, unused imports, impacted modules, unit and mocked tests (seconds).
- **Sub-task done:** contract test plus affected-area tests.
- **Epic done:** the code is tagged and frozen in a git worktree, full QA runs in the background (tagged scenarios, smoke set, integration, screens, coverage threshold, secret and dependency scans). The script binds test results to criteria IDs and writes the verification table. Closing the epic goes through `.devflow/scripts/verify.py close <epic>`; a red or empty row blocks it.
- **After merge:** `.devflow/scripts/cleanup.sh` lists known temporary branches, worktrees, files and images; it deletes only after you approve.
- **Single agent:** one agent does all the work and switches roles; in Claude Code a hook stops sub-agents and warns you.
- Pushes, PRs, issues, tags and releases need the user's explicit approval. The user can grant opening, closing and editing issues, opening, merging, closing and editing PRs into `develop`, pushing one feature branch, and cleanup to the agent (`.devflow/scripts/grants.py`); the guard still asks when the proof is missing, and always before a PR that changes the agent's own rules is merged.
- **AI trail:** an agent's commits carry `AI-Model`, so `git log --grep='^AI-Model: ...'` shows what a model wrote; the author stays the person.

## Quick start

Install the `devflow` skill once (it bundles the kit), then use it in any project:

```
docs/install-skill.sh                 # once, from this repository
# then, in your AI tool, inside a project:
/devflow init                      # add the skeleton, install git hooks, fill qa.conf and docs/project-profile.md
/devflow migrate --scope kit       # only the kit files (.devflow/, .claude/settings.json), no plan conversion; default: --scope all. An existing settings.json is merged, not replaced
/devflow migrate                   # instead of init, for a project that is already under way: survey, skeleton, then convert the old plan with your approval
/devflow update                    # later: bring the project up to the installed kit version (dry run first)
/devflow qa                        # fill or revise qa.conf: the assistant evaluates the project and asks you the open points
/devflow permissions               # show what the agent may do without asking, and how to change it
/devflow gate                      # run the layered QA / epic closing gate
```

Without an AI tool: `docs/install-skill.sh --init ~/my-project`, then fill `.devflow/qa.conf` and `docs/project-profile.md`. Check the plan with `python3 .devflow/scripts/verify.py audit`.

`init` scans the project (CI, build files, linter and test configuration) and fills `.devflow/qa.conf` with the commands it finds, asks you about what the repository does not answer (with a recommendation), tries the commands and shows you the result. It also derives `docs/coding-standards.md` (naming, structure, error handling) from the code and asks you where the code is not consistent. Steps the project has no tool for stay empty; a configuration without any test command never counts as green.

`update` replaces kit files you have not changed, adds new ones, removes unchanged ones the kit dropped, and writes `<file>.new` for files you changed. It never touches the files that belong to your project: `.devflow/qa.conf`, `docs/project-profile.md`, `docs/coding-standards.md`, `docs/brainstorm/`, `docs/plan/epics/`, `docs/plan/STATUS.md` and `docs/logs/`. Projects with an older layout (`scripts/`, `plan/` and `logs/` in the root, or the kit under `docs/`) are moved. The installed version and the file list are kept in `.devflow/version` and `.devflow/manifest.tsv`.

See the sections below for install options and commands.

## Status (honest note)

The mechanical parts (scripts, evidence generation, hooks) were tested on small throw-away projects. In a 20-iteration trial on a toy project, 11 of 11 seeded bugs were caught; that is not proof for a real project. The `gh` commands and the skill in Claude Code are in use in this repository; the `glab` commands, the mobile section and the skill in Codex and OpenCode have not been tried. The real test is running a few epics on a real project.

This repository checks itself with its own gate: its `.devflow/qa.conf` runs the linters, all tests and a secret scan. Projects do not get that file but the empty `.devflow/templates/qa.conf`.

The audit gate looks only at traces in files. It answers "were our rules applied", not "is the software correct".

## Prerequisites

`git`, `bash`, `python3` (standard library only) and your provider's CLI: `gh` for GitHub, `glab` for GitLab.

## Skill installation

```
docs/install-skill.sh                         # user level: Claude Code, Codex and OpenCode
docs/install-skill.sh -t claude               # Claude Code only
docs/install-skill.sh -t codex,opencode       # several targets
docs/install-skill.sh -s project -p ~/project # into one project
docs/install-skill.sh --link                  # symlink instead of copy
docs/install-skill.sh --uninstall             # remove
docs/install-skill.sh --dry-run               # show what would happen
```

| Tool | User level | Project level |
|---|---|---|
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |
| Codex | `~/.agents/skills/` | `.agents/skills/` |
| OpenCode | `~/.config/opencode/skills/` | `.opencode/skills/` |

Override with `CLAUDE_SKILLS_DIR`, `CODEX_SKILLS_DIR`, `OPENCODE_SKILLS_DIR` if a tool changes its path. Restart the tool after installing.

## Evidence and audit

```
python3 .devflow/scripts/verify.py audit           # audit plan files; --remote also compares them with GitHub (session start)
python3 .devflow/scripts/verify.py close E01         # epic closing gate
python3 .devflow/scripts/verify.py approve E01-C3 yes   # record your manual yes/no answer
.devflow/scripts/quick.sh                             # quick layer, every change; a green run leaves the receipt that pre-commit checks
.devflow/scripts/full_qa.sh --freeze E01              # full QA on a frozen copy; result in docs/logs/qa/E01.md
```

Criteria carry IDs (`E01-C1`) and the proving test carries the ID in its name (`test_E01_C1_...`). Tests emit JUnit XML (`JUNIT_GLOB` in `.devflow/qa.conf`); full QA fills the verification table from it.

## Developing the kit

```
brew install shellcheck ruff gitleaks uv     # the tools .devflow/qa.conf uses
.devflow/scripts/install-hooks.sh            # once per clone
.devflow/scripts/quick.sh                    # linters and all tests, about 30 s; its receipt is needed to commit code
python3 -m unittest discover -s docs/tests   # only the tests, without extra tools (slower)
```

Bump `VERSION` in every PR that changes a file the kit ships to projects: MINOR for new behavior, PATCH for fixes. `/devflow update` shows the installed and the kit version, so the number is how projects notice a change.

## Language rule

Conversation may be in your language, but everything written to the repo is English: commit messages, PR and issue text, `.md` files, code comments.

---

## Türkçe

**dev-workflow-kit**, CI/CD sunucusu olmayan ve her şeyi kendi dizüstü bilgisayarında çalıştıran tek kişilik bir geliştirici için tek bir çalışma düzenidir: **issue → dal → PR → test → kanıt → kapanış.** Yapay zekâ asistanları (Claude Code, Codex, OpenCode) bu dosyaları okuyarak aynı kurallarla çalışır. Giriş dosyası `AGENTS.md`; ayrıntılar `.devflow/` altındadır.

Üç problemi çözmeye çalışır:

1. **Yavaşlamadan kalite.** Ağır testler her değişiklikte değil, epik sonunda dondurulmuş kopyada arka planda koşar.
2. **"Bitti" demenin kanıtı.** Kabul kriterleri kimlik taşır (`E01-C1`); kanıt tablosunu asistan değil test koşusu doldurur. Otomatik test edilemeyen kriterler için betik sana evet/hayır sorar.
3. **Kuralların gerçekten uygulanması.** Kurallar yalnızca yazılı bırakılmaz; git hook'ları, Claude Code koruması ve denetim betiğiyle zorlanır.

**İçerik:** yönergeler (`.devflow/`), giriş dosyası (`AGENTS.md`), kurulabilir skill (`docs/skills/devflow`; `/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`), betikler (`.devflow/scripts/`), plan ve GitHub şablonları, Claude Code koruması (`.claude/settings.json`).

**Hızlı başlangıç:** `docs/install-skill.sh` ile skill bir kez kurulur; sonra her projede `/devflow init` iskeleti ekler, git hook'larını açar ve `qa.conf` ile "Proje profili"ni doldurur. Zaten ilerlemiş bir projede (planı, issue'ları, açık dalları olan) `init` yerine `/devflow migrate` kullanılır: önce hiçbir şeyi değiştirmeden durumu çıkarır, engelleri (kurala uymayan dal adları, eksik `develop`) bildirir, iskeleti kurar ve eski planı yalnızca senin onayınla kit biçimine çevirir. `/devflow update` projeyi kurulu kit sürümüne getirir: değiştirmediğin dosyaları yeniler, değiştirdiklerin için `<dosya>.new` yazar. `/devflow qa` ile asistan projeyi değerlendirir, depodan çıkaramadığı noktaları önerisiyle birlikte sana sorar ve `qa.conf` dosyasını doldurup dener. Merge sonrası temizlik atlanmaz: asistana hatırlatılır, geride kalan dalları denetim bildirir. `/devflow permissions` ajanın hangi adımları sormadan yapabileceğini gösterir; yetkiyi yalnızca sen, kendi terminalinde verirsin. Kitin dosyaları ve ayarı (`qa.conf`) `.devflow/` altındadır ve commit'lenir; `docs/` yalnızca projenin kendi dosyalarını tutar. Fikirler `docs/brainstorm/` içinde tartışılır, anlaşılan taslak `docs/plan/` altında epik ve alt görevlere dönüşür. Kodlama standartları mevcut koddan çıkarılıp `docs/coding-standards.md` dosyasına yazılır. Ayrıntı için yukarıdaki *Quick start* bölümüne bak.

**Durum (dürüst not):** Mekanik parçalar küçük deneme projelerinde sınandı; 20 iterasyonluk denemede tohumlanmış 11 hatanın 11'i yakalandı, ancak bu bir oyuncak proje olduğundan gerçek projeyi kanıtlamaz. `gh` komutları ve Claude Code'daki skill bu depoda kullanılıyor; `glab` komutları, mobil bölümü ve skill'in Codex ile OpenCode'da yüklenmesi denenmedi. Denetim kapısı yalnızca dosyalardaki izlere bakar: "yazdığımız kurallar uygulandı mı" sorusunu cevaplar, "yazılım doğru mu" sorusunu değil.

**Tek ajan kuralı:** Bütün işi tek ajan yapar, gerekirse rol değiştirir (planlayan, geliştiren, gözden geçiren, QA). Alt ajan açılmaz; Claude Code'da bir hook bunu durdurur ve uyarı gösterir.

**Yapay zekâ izi:** Ajanın commit'leri `AI-Model: <model>` satırını taşır; `git log --grep='^AI-Model: ...'` hangi modelin ne yazdığını gösterir. Commit'in yazarı kişi olarak kalır.

**Dil kuralı:** Konuşma kendi dilinde olabilir; ama commit mesajları, PR/issue metinleri, `.md` dosyaları ve kod yorumları dahil repoya yazılan her şey İngilizcedir.
