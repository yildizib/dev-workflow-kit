# dev-workflow-kit

[English](README.md) | **Türkçe**

Her yazılım projesinde kullanılacak çalışma yönergeleri, kalite betikleri ve bir skill. Giriş dosyası **AGENTS.md**; ayrıntılar `docs/` altında.

## Nedir, neden var?

Tek başına çalışan, CI/CD sunucusu olmayan, her şeyi kendi dizüstü bilgisayarında koşturan bir geliştirici için tek bir çalışma düzeni: **issue → dal → PR → test → kanıt → kapanış.** Yapay zekâ asistanları (Claude Code, Codex, OpenCode) bu dosyaları okuyarak aynı kurallarla çalışır.

Üç problem çözülmeye çalışıldı:

1. **Yavaşlamadan kalite.** Ağır testler her değişiklikte değil, epik sonunda ve dondurulmuş kopyada arka planda koşar. Geliştirici beklemez.
2. **"Bitti" demenin kanıtı.** Kabul kriterleri kimlik taşır (`E01-K1`), kanıt tablosunu asistan değil test koşusu doldurur. Otomatik test edilemeyen kriterler için betik sana evet/hayır sorar.
3. **Kuralların gerçekten uygulanması.** Araştırmalar, yapay zekâ asistanlarının yazılı süreç kurallarının yaklaşık yarısını atladığını gösteriyor. Bu yüzden kurallar git hook'ları, Claude Code koruması ve bir denetim betiğiyle zorlanır; yalnızca yazılı bırakılmaz.

Ne içerir: yönergeler (`docs/`), giriş dosyası (`AGENTS.md`), kurulabilir bir skill (`skills/epic-qa-gate`), betikler (`scripts/`: hızlı katman, tam QA, kanıt ve denetim, hook'lar, temizlik), plan şablonları ve GitHub şablonları.

**Durum (dürüst not):** Mekanik parçalar (betikler, kanıt üretimi, hook'lar) küçük deneme projelerinde sınandı. 20 iterasyonluk bir denemede tohumlanmış 11 hatanın 11'i yakalandı; bu deneme bir oyuncak proje üzerindeydi ve gerçek projeyi kanıtlamaz. `gh`/`glab` komutları belgelerden yazıldı, mobil bölümü ve araçların skill'i gerçekten yüklemesi gerçek projede denenmedi. Asıl sınav gerçek bir projede birkaç epik koşturmak.

Her kural şunu varsayar: kod yalnızca dosyalardaki izlere bakar, "yazılım doğru mu" sorusunu cevaplamaz; "yazdığımız kurallar uygulandı mı" sorusunu cevaplar.

## Yapı

```
yonerge-paketi/
  AGENTS.md                 giriş dosyası (asistan ve geliştirici önce bunu okur)
  CLAUDE.md                 Claude Code için: @AGENTS.md
  README.md                 bu dosya
  install-skill.sh          skill kurulumu (Claude Code, Codex, OpenCode) ve proje iskeleti
  docs/
    workflow/
      issue-yazma.md        issue yazma kuralları (amaç, kabul kriteri, kapsam dışı)
      oturum-devri.md       oturum başı ve sonu, plan/DURUM.md durum dosyası
      git-workflow.md       issue, dal, PR, release, hotfix
      planlama-ve-takip.md  epik/alt iş dosyaları, issue eşitleme, doğrulama dosyası
    architecture/
      karar-kayitlari.md    mimari karar kayıtları (ADR) yönergesi
      adr/0000-sablon.md    ADR şablonu
    qa/
      genel-qa-standardi.md her değişiklikte yapılacak kontroller
      test-yapisi.md        test katmanları, senaryolar, hız, coverage eşiği
      hata-duzeltme.md     hata düzeltme: önce kırmızı test
      deneme-sonuclari.md   skill'in 20 iterasyonluk denemesi
    security/
      guvenlik.md           gizli bilgi, bağımlılık taraması, yapay zekâya verilenler
  skills/
    epic-qa-gate/SKILL.md   epik kapısı yönergesi, aynı zamanda skill
  scripts/
    qa.conf                 proje komutları (doldurulur)
    quick.sh                hızlı katman
    full_qa.sh              tam QA, --freeze ile dondurulmuş kopyada arka planda
    dogrula.py              kanıt tablosu üretimi, elle onay soruları, plan denetimi, epik kapatma kapısı
    hooks/                  git hook'ları (pre-commit, commit-msg, pre-push) ve claude-guard.py (Claude Code koruması)
    hooks-kur.sh            git hook'larını açar (bir kez çalıştır)
    temizle.sh              birleşme sonrası geçici dal, worktree, dosya, imaj temizliği (önce listeler)
  .claude/settings.json     Claude Code: onay soran komutlar ve engelleyici koruma
  .github/                  issue şablonu (gorev.md) ve PR şablonu
  plan/                     epik, görev ve doğrulama dosyaları (şablonlar _templates/ altında)
  logs/qa/                  tam QA raporları ve çıktıları (git'e girmez)
```

## Ön koşullar

`git`, `bash`, `python3` (yalnızca standart kütüphane) ve depo sağlayıcınızın CLI'ı: GitHub için `gh`, GitLab için `glab`.

## Skill kurulumu

```
./install-skill.sh                      # kullanıcı düzeyinde: Claude Code, Codex ve OpenCode
./install-skill.sh -t claude            # yalnızca Claude Code
./install-skill.sh -t codex,opencode    # birden çok hedef
./install-skill.sh -s project -p ~/proje   # bir projenin içine
./install-skill.sh --link               # kopya yerine sembolik bağ (kaynak güncellenince hepsi güncellenir)
./install-skill.sh --uninstall          # kaldır
./install-skill.sh --dry-run            # ne yapacağını göster
```

| Araç | Kullanıcı düzeyi | Proje düzeyi |
|---|---|---|
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |
| Codex | `~/.agents/skills/` | `.agents/skills/` |
| OpenCode | `~/.config/opencode/skills/` | `.opencode/skills/` |

Bu yollar araçların dokümanlarından alınmıştır. Bir araç sürümünde değişirse ortam değişkeniyle ezebilirsiniz: `CLAUDE_SKILLS_DIR`, `CODEX_SKILLS_DIR`, `OPENCODE_SKILLS_DIR`. Kurulumdan sonra aracı yeniden başlatın.

## Bir projeye eklemek

```
./install-skill.sh --init ~/yeni-proje
```

Bu komut AGENTS.md, CLAUDE.md, docs, scripts, plan, logs, .github, .claude ve .gitignore dosyalarını projeye kopyalar (var olanın üzerine yazmaz) ve skill'i proje içine koyar. Sonra:

1. `scripts/qa.conf` dosyasını projenizin komutlarıyla doldurun.
2. AGENTS.md içindeki "Proje profili" bölümünü doldurun.
3. `scripts/hooks-kur.sh` çalıştırın (git hook'ları).
4. GitHub'da varsayılan dalı `develop` yapın, `main` ve `develop` için dal korumasını açın (docs/workflow/git-workflow.md).

## Tam QA

```
scripts/quick.sh                  # her değişiklikte
scripts/full_qa.sh --freeze E01   # epik bitince: etiketler, dondurulmuş kopyada arka planda koşar
cat logs/qa/E01.md                # sonuç: RESULT: GREEN veya RED
```

## Kanıt ve denetim

```
python3 scripts/dogrula.py denetle           # plan dosyalarını denetle, bayrakları listele (oturum başında)
python3 scripts/dogrula.py kapat E01         # epik kapatma kapısı: elle kriterleri sorar, kanıtı denetler
python3 scripts/dogrula.py onay E01-K3 evet  # asistan, senin sohbetteki cevabını kaydeder
```

Kabul kriterleri `E01-K1` kimliği taşır, kanıtlayan test kimliği adında taşır (`test_E01_K1_...`). Testler JUnit XML üretir (`scripts/qa.conf` içinde `JUNIT_GLOB`). Tam QA, doğrulama tablosunu bu çıktıdan kendisi doldurur; elle yazılmaz ([planlama yönergesi](docs/workflow/planlama-ve-takip.md)).
