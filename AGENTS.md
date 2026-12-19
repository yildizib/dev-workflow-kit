# AGENTS.md

Bu dosya projenin giriş noktasıdır. Yapay zekâ asistanı ve geliştirici önce bunu okur. **Her oturumun başında ardından `plan/DURUM.md` okunur** (nerede kaldık, sıradaki iş); oturum sonunda güncellenir. Ayrıntı: [docs/workflow/oturum-devri.md](docs/workflow/oturum-devri.md)

Ayrıntılar `docs/` altındadır; ilgili işe başlarken ilgili dosyayı oku.

## Her zaman geçerli kurallar

1. **Issue olmadan dal açma.** `main` ve `develop` dallarına doğrudan commit atma. Dal adı: `feature/<issue-no>/<kısa-açıklama>`. Her değişiklik PR ile `develop`'a gider. Ayrıntı: [docs/workflow/git-workflow.md](docs/workflow/git-workflow.md)
2. **Her değişiklikte:** statik kontrol, format, gereksiz import temizliği, etkilenen yerlerin yeniden değerlendirilmesi, değişiklik ve etkileri için hedefli testler. Tam derleme veya tam test değil. Ayrıntı: [docs/qa/genel-qa-standardi.md](docs/qa/genel-qa-standardi.md)
3. **Alt iş bitince:** hızlı katman ve sözleşme testi yeşil. **Epik bitince:** kod etiketlenip dondurulmuş kopyada tam QA arka planda koşar; yeşilse epik kapanır. Ayrıntı: [skills/epic-qa-gate/SKILL.md](skills/epic-qa-gate/SKILL.md)
4. **Her issue** amaç, test edilebilir kabul kriterleri ve kapsam dışı içerir. Ayrıntı: [docs/workflow/issue-yazma.md](docs/workflow/issue-yazma.md)
5. **Plan yerel dosyalardadır** (`plan/` klasörü); GitHub issue'ları onun yansımasıdır. Asistan görev dosyalarını kendisi günceller; **doğrulama dosyasını betik üretir** (`scripts/dogrula.py`), asistan veya geliştirici elle yazmaz. Kabul kriterleri `E01-K1` kimliği taşır, kanıtlayan test kimliği adında taşır. BOS veya KIRMIZI doğrulama satırı varsa epik kapanmaz (kapı: `dogrula.py kapat`). Ayrıntı: [docs/workflow/planlama-ve-takip.md](docs/workflow/planlama-ve-takip.md)
6. **Hata düzeltmesi testle başlar:** önce hatayı yeniden üreten kırmızı test, sonra düzeltme. Ayrıntı: [docs/qa/hata-duzeltme.md](docs/qa/hata-duzeltme.md)
7. **Gizli bilgi koda, repoya ve asistana girmez.** Commit öncesi gizli bilgi taraması, epik sonunda bağımlılık taraması. Ayrıntı: [docs/security/guvenlik.md](docs/security/guvenlik.md)

## Kullanıcı onayı gerektiren adımlar

Aşağıdakiler uzak sistemi etkiler veya geri alması zordur. Kullanıcı açıkça istemeden yapma:

- Uzak depoya push
- PR açma ve birleştirme
- Etiket (tag) atma ve release oluşturma (epik kapısının yerel `epic-<epik>-rc` etiketi hariç, o iş akışının parçasıdır; uzak depoya göndermek onay ister)
- Issue açma, kapatma, düzenleme
- Dosya veya dal silme (birleşmiş feature dalının silinmesi hariç, o iş akışının parçasıdır). Birleşme sonrası temizlik: `scripts/temizle.sh` önce listeler, listeyi göster, onay al, sonra `--uygula`.

## Hangi yönerge ne zaman

| Durum | Oku |
|---|---|
| Oturuma başlıyor veya oturumu bitiriyorsun | docs/workflow/oturum-devri.md |
| Yeni özellik planlıyorsun, epik veya alt iş yazıyorsun | docs/workflow/planlama-ve-takip.md |
| Issue yazıyorsun veya alt işi tanımlıyorsun | docs/workflow/issue-yazma.md |
| Dal açıyor, commit atıyor, PR açıyor, release çıkarıyorsun | docs/workflow/git-workflow.md |
| Kod değiştiriyorsun | docs/qa/genel-qa-standardi.md |
| Alt işi veya epiği kapatıyorsun | skills/epic-qa-gate/SKILL.md |
| Anahtar, token, bağımlılık, asistana veri verme konusu var | docs/security/guvenlik.md |
| Önemli bir teknoloji veya yapı seçimi yapıyorsun, eski bir kararı arıyorsun | docs/architecture/karar-kayitlari.md |
| Test yazıyorsun, senaryo, coverage veya test hızı konusu var | docs/qa/test-yapisi.md |
| Hata düzeltiyorsun | docs/qa/hata-duzeltme.md |
| Sürecin neden böyle olduğunu merak ediyorsun | docs/qa/deneme-sonuclari.md |

## Proje profili (her yeni projede doldur)

```
Proje:
Dil ve araçlar:
Depo sağlayıcısı (GitHub: gh CLI | GitLab: glab):
Mobil proje mi (evet/hayır):
Risk seviyesi (düşük/orta/yüksek):
Epik azami süresi:
Kritik çekirdek (her değişiklikte test):
Statik kontrol komutu:
Format komutu:
Etkilenen modülleri derleme komutu:
Hedefli test komutu:
Hızlı katman komutu (scripts/quick.sh, qa.conf'u okur):
Sözleşme testi komutu:
Tam QA komutu (scripts/full_qa.sh --freeze <epik>):
Gizli bilgi tarama komutu:
Bağımlılık tarama komutu:
Duman testi senaryosu:
İlk sürüm için bitti tanımı (N senaryo):
```

## Notlar

- Claude Code kullanıyorsan proje kökündeki `CLAUDE.md` dosyasına tek satır yaz: `@AGENTS.md`. Böylece aynı giriş dosyası kullanılır.
- Uzak işlemler GitHub'da `gh`, GitLab'da `glab` CLI ile yapılır (ayrıntı: docs/workflow/git-workflow.md, bölüm 0).
- **Zorlama katmanı:** kurallara uyum yalnızca yönergeye bırakılmaz. `scripts/hooks-kur.sh` git hook'larını açar (main/develop'a commit ve push yok, dal adı, commit mesajında issue no, gizli bilgi taraması). `.claude/settings.json` Claude Code'da `--no-verify` ve force push'u engeller, push/PR/issue/tag adımlarında sana sorar. `python3 scripts/dogrula.py denetle` planı denetler.
- Skill kurulumu: `./install-skill.sh` (Claude Code, Codex ve OpenCode). Ayrıntı README.tr.md.
- `plan/` planlama dosyalarının, `logs/` tam QA raporlarının ve çıktılarının yeridir (`logs/qa/`). Komutlar `scripts/qa.conf` dosyasında tanımlanır.
