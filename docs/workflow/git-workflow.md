# Git workflow yönergesi

Her projede aynıdır. Tek kişilik çalışmada bile uygulanır: PR, tek başına çalışırken senin kalite kapındır.

## 0. Araç: gh veya glab

Depo **GitHub'daysa tüm uzak işlemler `gh` CLI ile** yapılır: issue açma ve kapatma, PR açma ve birleştirme, release ve etiket. GitLab'daysa `glab` kullanılır. Proje hangisini kullanıyorsa AGENTS.md "Proje profili"nde yazar.

| İş | GitHub (`gh`) | GitLab (`glab`) |
|---|---|---|
| Giriş | `gh auth login` | `glab auth login` |
| Issue aç | `gh issue create --title "..." --body-file ...` | `glab issue create --title "..." --description "..."` |
| PR / MR aç | `gh pr create --base develop --title "#42 ..." --body "Closes #42"` | `glab mr create --target-branch develop --title "#42 ..." --description "Closes #42"` |
| Birleştir | `gh pr merge --squash --delete-branch` | `glab mr merge --squash --remove-source-branch` |
| Release | `gh release create v1.4.0 --notes-file ...` | `glab release create v1.4.0 --notes-file ...` |
| Durum kontrolü | `gh pr checks` | `glab ci status` |

GitLab ayarları: varsayılan dal `develop`, `main` ve `develop` korumalı (doğrudan push kapalı, birleştirme için merge request zorunlu), "birleşince kaynak dalı sil" ve "squash" açık. `Closes #42` ifadesi GitLab'da da yalnızca varsayılan dala birleşince issue'yu kapatır.

`gh` ve `glab` kimlik bilgileri kendi anahtar kasalarında tutulur; token hiçbir dosyaya veya repoya yazılmaz ([güvenlik yönergesi](../security/guvenlik.md)).

## 1. Temel kurallar

- `main` ve `develop` dallarına **asla doğrudan commit atılmaz.** Her değişiklik bir dalda yapılır ve PR ile birleşir.
- Her iş bir **issue** ile başlar. Issue olmadan dal açılmaz.
- Dal adı issue numarasından türer. Commit mesajları da issue numarasını taşır.
- PR, hızlı katman (format, import, unit, mock) ve sözleşme testi yeşil olmadan birleşmez.
- Birleşince issue kapanır, yerel ve uzak dal silinir.

## 2. Dallar

| Dal | Açıldığı yer | Birleştiği yer | Not |
|---|---|---|---|
| `main` | | | Yalnızca yayınlanmış sürümler. Her birleşme etiketlenir. |
| `develop` | | | Sürekli entegrasyon dalı. Feature PR'ları buraya gelir. |
| `feature/<issue-no>/<kısa-açıklama>` | `develop` | `develop` | Örnek: `feature/42/mesaj-sayfalama` |
| `release/<sürüm>` | `develop` | `main` ve `develop` | Örnek: `release/1.4.0` |
| `hotfix/<issue-no>/<kısa-açıklama>` | `main` | `main` ve `develop` | Yayındaki acil hata için |

Kısa açıklama küçük harf, tire ile ayrılmış, en fazla 4-5 kelimedir.

## 3. Bir işin yaşam döngüsü

1. **Plan:** İş, yerel görev dosyası olarak yazılır ([Planlama ve takip yönergesi](planlama-ve-takip.md)).
2. **Issue:** Her görev için GitHub (veya GitLab) issue'su kullanıcı onayıyla açılır ([issue yazma yönergesi](issue-yazma.md), şablon: `.github/ISSUE_TEMPLATE/gorev.md`). Numara görev dosyasına geri yazılır.
3. **Dal:** `develop` güncellenir, dal `feature/<issue-no>/<kısa-açıklama>` adıyla açılır. Görev dosyasına dal adı yazılır, durum `in_progress` olur.
4. **Geliştirme:** [Genel QA standardı](../qa/genel-qa-standardi.md) her değişiklikte uygulanır. Commit mesajı `#42 kısa açıklama` biçimindedir.
5. **PR öncesi öz-inceleme:** PR açmadan önce değişiklik (`git diff develop...HEAD`) ayrı bir turda gözden geçirilir. Yapay zekâ asistanı kullanılıyorsa bu inceleme asistanın ayrı bir turudur ve kodu yazdığı bağlamdan bağımsız bakar. Kontrol edilenler:
   - Her kabul kriteri karşılanmış mı, kanıtlayan test var mı?
   - Kapsam dışına taşan değişiklik var mı? (issue'da yazılmayan dosya veya davranış)
   - Gizli bilgi, kullanılmayan kod veya import, unutulmuş hata ayıklama satırı var mı?
   - Etkilenen yerler ve testleri değerlendirildi mi?
   Bulgular düzeltilir; kalan notlar PR açıklamasına "Öz-inceleme" başlığıyla yazılır.
6. **PR:** (Push ve PR açma kullanıcı onayıyla.) Taban dal `develop`. PR açıklamasında `Closes #42` yazar. Hızlı katman ve sözleşme testi yeşil olmalı.
7. **Birleştirme:** PR kullanıcı onayıyla birleşir. Varsayılan yöntem *squash merge*dür (her iş develop'ta tek commit).
8. **Kapanış:** Issue kendiliğinden kapanır. Uzak dal silinir (GitHub'da "otomatik sil" açık). Yerel dal silinir:
   ```
   git checkout develop && git pull --prune
   git branch -d feature/42/mesaj-sayfalama
   ```
9. **Eşitleme:** Görev dosyasındaki durum `completed` olur, doğrulama dosyası ([bkz. planlama yönergesi](planlama-ve-takip.md)) güncellenir.

10. **Temizlik (son adım):** PR birleştikten, issue kapandıktan ve ilgili testler (alt iş için hızlı katman ve sözleşme testi, epik için tam QA) geçtikten sonra bilinen geçici şeyler temizlenir: birleşmiş yerel dallar, bitmiş QA worktree'leri, eskimiş uzak izleme dalları, geçici dosyalar ve `qa.conf`'ta adı yazılan geçici Docker imajları.
    ```
    scripts/temizle.sh            # yalnızca listeler, hiçbir şey silmez
    scripts/temizle.sh --uygula   # listelenenleri siler
    ```
    Önce listele, listeyi kullanıcıya göster, onay al, sonra `--uygula`. Betik yalnızca bilinen geçici şeylere dokunur: `main`, `develop`, `release/*`, devam eden QA worktree'si, loglar, raporlar ve etiketler silinmez; Docker'a yalnızca `TEMP_DOCKER_IMAGES` içinde adı yazılan imajlar için dokunulur. Birleşmiş feature dalının silinmesi iş akışının parçasıdır; geri kalan her silme kullanıcı onayı ister.

## 4. Issue otomatik kapanması için gerekli ayar

GitHub ve GitLab, `Closes #42` ifadesiyle issue'yu yalnızca PR **varsayılan dala** birleşince kapatır. Feature PR'ları `develop`'a gittiği için:

- Depoda **varsayılan dalı `develop` yap.** (Ayarlar, Branches.)
- Release `main`'e birleşirken ilgili issue'lar zaten kapalıdır.

## 5. Dal koruması (depo ayarı)

`main` ve `develop` için:
- Doğrudan push kapalı, PR zorunlu.
- Durum kontrolü (hızlı katman) zorunlu.
- Kuralları yöneticiler de atlayamasın ("include administrators").
- Birleşen dallar otomatik silinsin.

## 6. Release

1. `develop` stabil olunca `release/<sürüm>` açılır.
2. Release dalında yalnızca hata düzeltmesi ve sürüm numarası değişir.
3. Release dalında **tam QA** koşar ([Epic QA Gate yönergesi](../../skills/epic-qa-gate/SKILL.md)). Yeşil olmadan ilerlenmez.
4. PR ile `main`'e birleşir, birleşme commit'i etiketlenir: `v1.4.0`.
5. Aynı dal `develop`'a geri birleşir (düzeltmeler kaybolmasın).
6. Release dalı silinir. Sürüm notu (hangi issue'lar girdi) etikete eklenir.

**Sürüm numarası:** `MAJOR.MINOR.PATCH`.
- MAJOR: uyumsuz değişiklik
- MINOR: geriye uyumlu yeni özellik
- PATCH: geriye uyumlu hata düzeltmesi

## 7. Hotfix

Yayındaki hata için `main`'den `hotfix/<issue-no>/<açıklama>` açılır, PR ile `main`'e birleşir, PATCH sürümü etiketlenir, `develop`'a geri birleşir. Hızlı katman ve sözleşme testi yine zorunludur; tam QA mümkünse koşar, değilse hemen ardından.

## 8. Claude için talimat

- Issue olmadan dal açma. Önce görev dosyasını ve issue'yu oluştur, numarayı dosyaya yaz.
- `main` ve `develop` üzerinde commit atma.
- PR'ı açmadan önce hızlı katman ve sözleşme testini çalıştır ve öz-incelemeyi ayrı bir turda yap; bulguları PR açıklamasına yaz.
- Uzak işlemleri depo sağlayıcısına göre `gh` (GitHub) veya `glab` (GitLab) ile yap; sağlayıcıyı AGENTS.md proje profilinden oku.
- Birleşme ve testler bittikten sonra `scripts/temizle.sh` ile listele; listeyi göster, onay al, sonra `--uygula`. Listede olmayan hiçbir şeyi silme.
- Birleştirmeyi ve tag atmayı yalnızca kullanıcı onayıyla yap; birleşme sonrası yerel dalı sil ve görev dosyasını güncelle.
- Epik kapanırken kanıt dosyalarını (`kanit.json`, `verification.md`) `feature/<epik-issue-no>/kapanis` dalında PR ile gönder.
- Uzak depoya push, PR açma, birleştirme ve etiketleme geri alınması zor adımlardır: kullanıcının açık onayı olmadan yapma.

## 9. Başlangıç komutları (GitHub, `gh`)

```
gh issue create --title "..." --body-file plan/epics/E01/tasks/T03.md
git checkout develop && git pull
git checkout -b feature/42/mesaj-sayfalama
gh pr create --base develop --title "#42 Mesaj sayfalama" --body "Closes #42"
```

GitLab (`glab`) karşılıkları:

```
glab issue create --title "..." --description "$(cat plan/epics/E01/tasks/T03.md)"
git checkout develop && git pull
git checkout -b feature/42/mesaj-sayfalama
glab mr create --target-branch develop --title "#42 Mesaj sayfalama" --description "Closes #42"
```

Not: Komutlar belgelerden yazıldı, gerçek depoda henüz denenmedi. Bayrak adları sürüme göre değişebilir; `gh <komut> --help` / `glab <komut> --help` ile doğrula.

## 10. Zorlama: git hook'ları ve Claude Code koruması

Kurallar yalnızca yazılı kalmasın diye (araştırmalarda asistanlar yazılı süreç kurallarının yarısına yakınını atlıyor) üç katman vardır:

| Katman | Nerede | Ne yapar |
|---|---|---|
| Git hook'ları | `scripts/hooks/`, kurulum: `scripts/hooks-kur.sh` | `main`/`develop`'a commit ve push yok; dal adı `feature/<issue-no>/...`; commit mesajı `#<issue-no>` içerir; gizli bilgi taraması (`SECRETS_CMD`) geçmeli. Her araç ve insan için geçerli. |
| Claude Code koruması | `.claude/settings.json`, `scripts/hooks/claude-guard.py` | `--no-verify`, force push, main/develop'a push ve issue'suz dal açmayı engeller. Push, PR, issue, tag ve release komutlarında kullanıcıya sorar. |
| Denetim betiği | `scripts/dogrula.py denetle` | Plan dosyalarındaki eksikleri bayrak olarak listeler; epik kapatırken engeller. |

Hook'lar `git commit --no-verify` ile atlanabilir; bu yüzden Claude Code tarafında bu bayrak engellenir. Codex ve OpenCode'da yalnızca git hook'ları ve denetim betiği devrededir. Yeni depoda bir kez `scripts/hooks-kur.sh` çalıştır.

## 11. .gitignore: depoya girmeyenler

Depoda hazır bir `.gitignore` gelir (`install-skill.sh --init` ile projeye kopyalanır). Kural: **üretilebilen, kişiye özel veya gizli olan hiçbir şey commit edilmez.** Gruplar:

| Grup | Örnekler | Neden |
|---|---|---|
| Yapay zekâ araçlarının yerel dosyaları | `.claude/settings.local.json`, `CLAUDE.local.md`, `.claude/worktrees/`, `.opencode/node_modules/`, `.codex/auth.json` | Kişiye özeldir, yetki veya kimlik içerebilir. |
| Derleme çıktıları ve bağımlılıklar | `node_modules/`, `dist/`, `build/`, `target/`, `.venv/`, `__pycache__/`, `coverage/`, `*.jar`, `*.apk`, `*.aab`, `*.ipa`, `*.egg-info/` | Kaynaktan yeniden üretilir, depoyu şişirir, farkları gürültüyle doldurur. |
| Geçici dosyalar ve paketler | `*.log`, `*.tmp`, `*.bak`, `tmp/`, `.cache/`, `*.zip`, `*.tar.gz`, `local.properties` | Üretilebilir veya geçicidir; yayın paketleri release ile dağıtılır, depoda tutulmaz. |
| Editör ve işletim sistemi | `.idea/`, `.vscode/`, `.DS_Store` | Makineye özeldir. |
| Gizli anahtar dosyaları | `.env*` (`.env.example` hariç), `*.pem`, `*.key`, `*.keystore` | Gizli bilgi repoya girmez ([güvenlik yönergesi](../security/guvenlik.md)). |
| Çalışma kayıtları | `logs/*`, `plan/DURUM.md` | Sık değişir; epik dondurma temiz ağaç ister. |

Paylaşılan ayarlar (ör. `.claude/settings.json`, `.claude/skills/`, `.codex/config.toml`) ekiple veya projeyle ortaksa commit edilebilir; yerel olanlar edilmez. Projeye özgü bir derleme klasörü varsa `.gitignore`'a eklenir.

Claude için: yeni bir dosya türü üretilince (derleme çıktısı, önbellek, yerel ayar) commit etmeden önce `.gitignore` kapsıyor mu bak, kapsamıyorsa ekle. İzlenen bir dosya sonradan ignore edilecekse `git rm --cached <dosya>` kullan; bunu kullanıcıya söyle.
