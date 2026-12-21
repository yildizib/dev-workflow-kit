# dev-workflow-kit

**English** | [Türkçe](#türkçe)

A development workflow for solo developers who work with AI coding assistants and have no CI/CD server. It takes every change through the same path, **issue → branch → tests → PR → evidence → close**, and enforces that path on your own machine.

## What it is

dev-workflow-kit is a set of guidelines, scripts and git hooks that you add to a project. An installable skill, `devflow`, sets it up and keeps it current: `/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`.

- **For whom:** one developer, one laptop, one AI assistant at a time.
- **Works with:** Claude Code, Codex and OpenCode; GitHub (`gh`) and GitLab (`glab`); any programming language, because the project supplies its own test and lint commands.
- **What it adds:** `.devflow/` holds the kit (guidelines, scripts, hooks, settings). `docs/` holds what the project writes (plans, decisions, standards). `AGENTS.md` is the entry point for the assistant.

## Problems it solves

| Problem | What the kit does |
|---|---|
| The assistant says "done" without proof | Every acceptance criterion has an ID (`E01-C1`). The test run fills the evidence table, not the assistant. An epic with an empty or red row does not close. |
| Full tests on every change are slow; skipping them is risky | A quick layer runs what the change affects, in seconds. The full QA runs once per epic, in the background, on a frozen copy of the code. |
| Written rules are skipped | Git hooks block direct commits to `main` and `develop`, code without a green quick layer, secrets and private data. In Claude Code a guard also blocks force pushes and skipped hooks. |
| The assistant acts on the remote on its own | Pushes, PRs, merges and issues need your approval. You can grant single steps; the guard still asks when the proof for a step is missing. |
| Context is lost between sessions | The plan lives in the repository, and `docs/plan/STATUS.md` says where the work stopped and what comes next. |
| Nobody knows which model wrote what | Commits by an assistant carry an `AI-Model` line. The author stays the person. |

## How it works

1. **Plan.** An idea is discussed in `docs/brainstorm/` and becomes an epic with sub-tasks in `docs/plan/epics/`. Each sub-task gets an issue with testable acceptance criteria.
2. **Develop.** Each sub-task has its own branch (`feature/<issue-no>/<description>`). The quick layer runs on every change: static check, format, unused imports and the affected tests. A commit with code is accepted only after a green run on exactly that content.
3. **Merge.** The assistant reviews its own diff in a separate pass and opens a PR into `develop`. After the merge, `cleanup.sh` lists the leftover branches and worktrees and deletes them once you approve.
4. **Close the epic.** The code is tagged and frozen in its own worktree, and the full QA runs there while you go on working. The results are linked to the criteria. What cannot be tested automatically is put to you as a yes/no question.

## Getting started

You need `git`, `bash`, `python3` (standard library only) and `gh` or `glab`.

**1. Install the skill once**, from a clone of this repository, then restart your AI tool:

```
docs/install-skill.sh                    # Claude Code, Codex and OpenCode
docs/install-skill.sh -t claude          # one tool only; -h shows all options
```

**2. Set up a project**, in your AI tool, inside the project:

```
/devflow init                 # a new project
/devflow migrate              # a project already under way: converts its plan, with your approval
```

The assistant reads the project, fills `.devflow/qa.conf` with the test and check commands it finds, and asks you about the rest. Commit the `.devflow/` folder, make `develop` the default branch, and start with the first issue.

Without an AI tool, run `docs/install-skill.sh --init ~/my-project` and fill `.devflow/qa.conf` and `docs/project-profile.md` yourself.

## Commands

In the AI tool:

```
/devflow init                 # set up a new project
/devflow migrate              # set up a project already under way
/devflow migrate --scope kit  # add only the kit files, leave the plan alone
/devflow update               # bring the project to the installed kit version, dry run first
/devflow qa                   # fill or revise the test and check commands
/devflow gate                 # run the QA layers and close an epic
/devflow permissions          # show what the assistant may do without asking
```

In the terminal:

```
.devflow/scripts/quick.sh                              # quick layer: checks and tests for what changed
.devflow/scripts/full_qa.sh --freeze E01               # full QA of an epic, in the background
python3 .devflow/scripts/verify.py audit               # check the plan; --remote also compares it with GitHub
python3 .devflow/scripts/verify.py approve E01-C3 yes  # record your answer to a manual criterion
python3 .devflow/scripts/verify.py close E01           # closing gate of an epic
python3 .devflow/scripts/grants.py                     # show or change the permissions
.devflow/scripts/cleanup.sh                            # list what is left after a merge; --apply deletes it
```

`update` never overwrites your own files: `.devflow/qa.conf` and everything in `docs/`, such as `docs/plan/epics/`. If you changed a kit file, the new version is written next to it as `<file>.new`. With `migrate`, an existing settings.json is merged, not replaced.

## Limits

- **It checks the process, not the software.** The gate proves that the agreed tests ran and passed. It does not prove that they are the right tests.
- **It prevents mistakes, not evasion.** Someone who wants to get around the hooks can.
- **Protection differs by tool.** The guard and the block on sub-agents exist only in Claude Code. In Codex and OpenCode, the git hooks and the audit apply.
- **Not everything has been tried.** GitHub and Claude Code are in daily use in this repository. GitLab, the mobile steps, and the skill in Codex and OpenCode are untested.
- **The evidence is small.** In a 20-iteration trial on a toy project, 11 of 11 seeded bugs were caught ([results](.devflow/qa/trial-results.md)). That says little about a large project.

## Learn more

| Topic | File |
|---|---|
| All rules at a glance | [AGENTS.md](AGENTS.md) |
| Branches, PRs, releases, permissions | [git-workflow.md](.devflow/workflow/git-workflow.md) |
| Epics, criteria, evidence | [planning-and-tracking.md](.devflow/workflow/planning-and-tracking.md) |
| QA layers and the closing gate | [epic-qa-gate.md](.devflow/qa/epic-qa-gate.md) |
| Secrets and private data | [security.md](.devflow/security/security.md) |

## Developing the kit

```
brew install shellcheck ruff gitleaks uv     # the tools .devflow/qa.conf uses
.devflow/scripts/install-hooks.sh            # once per clone
.devflow/scripts/quick.sh                    # linters and the tests of what changed
python3 -m unittest discover -s docs/tests   # the full suite, without extra tools
```

This repository checks itself with its own gate. Bump `VERSION` in every PR that changes a file the kit ships to projects: MINOR for new behavior, PATCH for fixes. Everything written to the repository is in English; the Turkish section below is the only exception.

---

## Türkçe

Yapay zekâ asistanıyla çalışan ve CI/CD sunucusu olmayan tek kişilik geliştiriciler için bir geliştirme düzeni. Her değişikliği aynı yoldan geçirir (**issue → dal → test → PR → kanıt → kapanış**) ve bu yolu kendi makinende zorunlu kılar.

### Nedir

dev-workflow-kit, projene eklediğin yönergeler, betikler ve git hook'larından oluşur. Kurulabilir `devflow` skill'i bunları projeye ekler ve güncel tutar: `/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`.

- **Kimin için:** tek geliştirici, tek bilgisayar, aynı anda tek asistan.
- **Neyle çalışır:** Claude Code, Codex ve OpenCode; GitHub (`gh`) ve GitLab (`glab`). Test ve denetim komutlarını proje verdiği için programlama dilinden bağımsızdır.
- **Ne ekler:** `.devflow/` kitin kendisidir (yönergeler, betikler, hook'lar, ayarlar). `docs/` projenin yazdıklarını tutar (planlar, kararlar, standartlar). Asistanın giriş dosyası `AGENTS.md`'dir.

### Hangi sorunları çözer

| Sorun | Kitin çözümü |
|---|---|
| Asistan kanıt göstermeden "bitti" diyor | Her kabul kriterinin kimliği vardır (`E01-C1`). Kanıt tablosunu asistan değil, test koşusu doldurur. Boş veya kırmızı satırı olan epik kapanmaz. |
| Her değişiklikte tüm testler yavaş, atlamak riskli | Hızlı katman, değişikliğin etkilediği kısmı saniyeler içinde denetler. Tam QA epik başına bir kez, arka planda ve kodun dondurulmuş kopyasında koşar. |
| Yazılı kurallar atlanıyor | Git hook'ları `main` ve `develop`'a doğrudan commit'i, hızlı katmanı geçmemiş kodu, gizli anahtarları ve özel verileri engeller. Claude Code'da ek bir koruma, force push'u ve hook atlamayı da durdurur. |
| Asistan uzak depoda kendi başına işlem yapıyor | Push, PR, merge ve issue adımları onayını ister. Tek tek yetki verebilirsin; bir adımın kanıtı eksikse yine sorulur. |
| Oturumlar arasında bağlam kayboluyor | Plan depoda durur. `docs/plan/STATUS.md` işin nerede kaldığını ve sıradaki adımı söyler. |
| Neyi hangi modelin yazdığı bilinmiyor | Asistanın commit'leri `AI-Model` satırı taşır. Yazar olarak kişi kalır. |

### Nasıl çalışır

1. **Planla.** Fikir `docs/brainstorm/` içinde tartışılır, sonra `docs/plan/epics/` altında epik ve alt görevlere dönüşür. Her alt görevin, test edilebilir kabul kriterleri olan bir issue'su vardır.
2. **Geliştir.** Her alt görev kendi dalında yapılır (`feature/<issue-no>/<açıklama>`). Her değişiklikte hızlı katman koşar: statik denetim, biçim, kullanılmayan import'lar ve etkilenen testler. Kod içeren commit, ancak tam o içerik yeşil geçtiyse kabul edilir.
3. **Birleştir.** Asistan kendi değişikliğini ayrı bir turda gözden geçirir ve `develop`'a PR açar. Merge sonrasında `cleanup.sh` geride kalan dalları ve worktree'leri listeler, onayınla siler.
4. **Epiği kapat.** Kod etiketlenip ayrı bir worktree'de dondurulur; sen çalışmaya devam ederken tam QA orada koşar. Sonuçlar kriterlere bağlanır. Otomatik test edilemeyenler sana evet/hayır olarak sorulur.

### Başlangıç

Gerekenler: `git`, `bash`, `python3` (yalnızca standart kütüphane) ve `gh` ya da `glab`.

1. Bu deponun bir kopyasında `docs/install-skill.sh` çalıştır (yalnızca Claude Code için `-t claude`) ve yapay zekâ aracını yeniden başlat.
2. Projenin içinde, yeni projede `/devflow init`, zaten ilerlemiş projede `/devflow migrate` komutunu ver.
3. Asistan projeyi inceler, bulduğu test ve denetim komutlarını `.devflow/qa.conf` dosyasına yazar, kalanını sana sorar.
4. `.devflow/` klasörünü commit'le, `develop`'u varsayılan dal yap ve ilk issue ile başla.

### Komutlar

| Komut | Ne yapar |
|---|---|
| `/devflow init` | Yeni projeyi kurar |
| `/devflow migrate` | İlerlemiş projeyi kurar, eski planı onayınla dönüştürür; `--scope kit` yalnızca kit dosyalarını ekler |
| `/devflow update` | Projeyi kurulu kit sürümüne getirir; önce ne değişeceğini gösterir, projenin kendi dosyalarına dokunmaz |
| `/devflow qa` | Test ve denetim komutlarını doldurur veya gözden geçirir |
| `/devflow gate` | QA katmanlarını koşar ve epiği kapatır |
| `/devflow permissions` | Asistanın sormadan yapabileceklerini gösterir; yetkiyi yalnızca sen, kendi terminalinde verirsin |

Terminal komutları için yukarıdaki [Commands](#commands) bölümüne bak.

### Sınırlar

- **Yazılımı değil süreci denetler.** Kapı, kararlaştırılan testlerin koşup geçtiğini kanıtlar; doğru testler olduklarını kanıtlamaz.
- **Hatayı önler, kasıtlı aşmayı önlemez.** Hook'ları aşmak isteyen aşabilir.
- **Koruma araca göre değişir.** Ek koruma ve alt ajan engeli yalnızca Claude Code'da vardır. Codex ve OpenCode'da git hook'ları ve denetim betiği geçerlidir.
- **Her şey denenmedi.** GitHub ve Claude Code bu depoda her gün kullanılıyor. GitLab, mobil adımlar ve skill'in Codex ile OpenCode'daki hali denenmedi.
- **Kanıt küçük.** 20 iterasyonluk bir oyuncak projede, bilerek eklenen 11 hatanın 11'i yakalandı. Bu, büyük bir proje için pek bir şey söylemez.
