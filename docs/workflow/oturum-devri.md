# Oturum devri yönergesi

Yapay zekâ asistanı her oturuma hafızasız başlar. Bu yönerge, "bugün nerede bıraktım" sorusunu tek sayfada cevaplar: `plan/DURUM.md`. Planlama dosyaları işin tamamını taşır; durum dosyası yalnızca **şu anı** taşır.

## Durum dosyası (`plan/DURUM.md`)

- Tek sayfa, bir ekrandan uzun olmaz. Şablon: `plan/_templates/durum.md`.
- **Git'e girmez** (`.gitignore` içindedir). Sebebi: sık değişen bir dosya çalışma ağacını sürekli kirletir ve epik dondurma (`full_qa.sh --freeze`) temiz ağaç ister. Kaybolursa planlama dosyalarından, `git log`'dan ve açık PR/issue'lardan yeniden kurulur.
- Asistan kendisi yazar ve günceller. Gerçeğin kaynağı yine `plan/` dosyalarıdır; çelişki varsa `plan/` doğrudur, durum dosyası düzeltilir.

İçeriği:

1. **Son güncelleme:** tarih, saat.
2. **Aktif iş:** epik, alt iş, issue numarası, dal adı.
3. **Nerede kaldık:** 3-5 cümle. Ne bitti, ne yarım.
4. **Sıradaki iş:** tek, somut eylem (örn. "T04 için sözleşme testini yaz").
5. **Açık sorunlar ve engeller:** neden bekliyor, kime veya neye bağlı.
6. **Dikkat:** dokunulmaması gerekenler, geçici çözümler, yarım bırakılmış yerler.
7. **Son QA durumu:** hızlı katman ve en son tam QA raporunun (`logs/qa/...`) sonucu. Arka planda koşan tam QA varsa hangi etiketle başladığı.
8. **Son kararlar:** yalnızca kısa; önemli olanlar karar kaydına (ADR) gider.

## Oturum başında (asistan)

1. `AGENTS.md` dosyasını oku.
2. `plan/DURUM.md` dosyasını oku. Yoksa 3. adımdaki kontrollerden yeniden kur.
3. Tutarlılığı kontrol et: `git status`, bulunulan dal, `git log -5`, açık PR'lar ve issue'lar (`gh` veya `glab`), `logs/qa/` altındaki son rapor.
4. `python3 scripts/dogrula.py denetle` çalıştır; bayrakları (HATA, UYARI) listeye ekle.
5. Durum dosyası ile gerçek durum arasındaki farkları (başka dalda olmak, commit edilmemiş değişiklik, kırmızı rapor) kullanıcıya **kısaca** bildir.
6. "Sıradaki iş" ile devam etmeyi öner ve onayla ilerle.

## Oturum sonunda (asistan)

1. Yarım kalan iş varsa güvenli bir noktaya getir: çalışan bir hızlı katman, açıklayıcı bir commit (aktif feature dalında).
2. `plan/DURUM.md` dosyasını güncelle; "Sıradaki iş" bir sonraki oturumun ilk eylemi olacak kadar net olsun.
3. Görev dosyalarının ve doğrulama dosyasının durumunu eşitle.
4. Arka planda tam QA koşuyorsa bunu durum dosyasına yaz; sonuç geldikçe oturum başında kontrol edilir.
5. Kullanıcıya iki cümlelik özet ver: ne yapıldı, sırada ne var.

## Ne zaman ek güncelleme

Oturum sonunu beklemeden şu anlarda da güncellenir: alt iş bitince, kırmızı bir QA sonucu gelince, bir engel çıkınca, dal değişince.

## Claude için talimat

- Her oturumun ilk işi durum dosyasını okumaktır; kullanıcıdan "nerede kaldık" diye sormadan önce dosyaya ve git durumuna bak.
- Dosyaya tahmin yazma. Bilmediğin şeyi "bilinmiyor" diye yaz.
- Durum dosyasını commit etme ve kullanıcının onayı olmadan başka yere gönderme.
