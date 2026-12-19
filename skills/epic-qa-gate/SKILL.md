---
name: epic-qa-gate
description: Katmanlı QA ve epik kapanış kapısı. Geliştirme sırasında hızlı testleri, alt iş bitince sözleşme testini, epik bitince arka planda tam QA'yı çalıştırır; tam QA yeşilse epiği kapatır. Epik/alt iş planlarken, bir alt işi veya epiği bitirirken, "QA koş", "epiği kapat" dendiğinde kullan.
---

# Epic QA Gate

Amaç: Kaliteden taviz vermeden hızlı ilerlemek. Ağır testler her adımda değil, doğru noktada çalışır.

> Test katmanları, senaryolar, hız ve coverage eşiği için: [Test yapısı](../../docs/qa/test-yapisi.md).

> Bu yönerge, günlük çalışma kurallarını anlatan **Genel QA Standardı** ile birlikte kullanılır ([Genel QA standardı](../../docs/qa/genel-qa-standardi.md)). Genel standart her değişiklik için, bu yönerge epik kapısı için geçerlidir.

## Üç katman

### Katman 1: Hızlı katman (her değişiklikte)
Saniyeler sürer. Her kod değişikliğinden sonra çalıştır:
- Format kontrolü (formatter / linter)
- Syntax ve hızlı derleme (sadece değişen modül)
- Kullanılmayan import ve ölü kod kontrolü
- Unit testler
- Mock'lu testler (frontend mock servislerle, server kendi içinde mock'larla)
- Değişikliğin etkilediği modüllerin testleri

**Test sınıflandırması test türüne göre değil maliyete göre yapılır.** Saniyeler süren her test, türü ne olursa olsun hızlı katmandadır. Özellikle şunları hızlı katmana al:
- Sınır değer testleri (limitin tam üstü ve altı)
- Tüm sayfaları baştan sona gezme testi (sayfalama, imleç)
- Kalıcılık kontrolü: veriyi yazan bağlantıdan farklı, ikinci bir bağlantıyla dosya veritabanından geri okuma (commit unutulmasını yakalar)
- Kaynak bazlı kural testi (limit veya yetki bir kullanıcıyı diğerini etkilemiyor mu, GET istekleri de yetkiye tabi mi)
Yalnızca gerçekten yavaş ve dış dünyaya bağlı testler (gerçek ağ, gerçek push, cihaz) epik kapısına kalır.

### Katman 2: Alt iş kapısı (alt iş bitince)
Bir alt iş ancak şu iki şart sağlanınca "bitti" sayılır:
1. Hızlı katman yeşil.
2. Sözleşme testi (contract test) yeşil: aynı API tanımından (OpenAPI/şema) hem istemci mock'u hem server cevabı doğrulanır. Mock ile gerçek arasındaki kayma burada yakalanır.

### Katman 3: Epik kapısı (epik bitince, tam QA)
Ağır testler yalnızca burada koşar:
- Tam derleme (tüm modüller, temiz build)
- Tüm unit + entegrasyon testleri
- Regresyon testleri
- Tüm ekranların işlevsel testleri
- Coverage eşiği (`COVERAGE_CMD`: değişen koda %80, kritik çekirdeğe %90; kanıtın yerine geçmez)
- Epiğin etiketli senaryoları (`$EPIC` ile süzülür) ve küçük duman seti; tam uçtan uca set yalnızca sürüm öncesi
- Ekrandan girilen verinin veritabanında doğrulanması (uçtan uca)
- Container/ortam ayarlarıyla gerçek bileşen etkileşimi (mobil <-> server <-> DB)
- Format, syntax, gereksiz import, uyarı kontrolü (tüm projede)
- Duman testi (aşağıya bak)

## Epik kuralları
- Bir epik 5-10 alt iş içerir ve en fazla 1-2 hafta sürer. Uzarsa böl.
- Risk yüksekse (para, güvenlik, sağlık) epikleri küçült, tam QA'yı daha sık koştur.
- Kritik çekirdek (şifreleme, ödeme hesabı, yetkilendirme) epik sonunu beklemez; her değişiklikte unit test ile korunur (sabit test vektörleri, "A şifreler B çözer" testi, sunucusuz).
- Gerçek dünyaya bağlı şeyler (push bildirimi ulaşıyor mu, boyut sınırı, arka planda anahtar erişimi) epik kapısında test edilir; mock'la doğrulanamaz.

## Mobil projeler (ekran testi ve gerçek push)

Mobil uygulamalarda epik kapısına iki adım daha girer. Bu bölüm henüz bir deneme projesinde doğrulanmadı; ilk mobil projede sonuçlara göre güncellenmelidir.

- **Ekran testi (`SCREEN_CMD`):** Tüm ekranlar emülatör veya gerçek cihazda otomatik UI testiyle açılır ve temel akışlar çalıştırılır (örnek araçlar: Flutter `integration_test`, Espresso, XCUITest, Maestro). Ekrandan girilen veri `DB_CHECK_CMD` ile sunucu veritabanında doğrulanır.
- **Gerçek push (`PUSH_CMD`):** Sunucudan gerçek bildirim servisi (FCM, APNs) üzerinden test cihazına bildirim gönderilir ve cihazın aldığı doğrulanır. Boyut sınırı, uygulama arka plandayken ve kapalıyken alma ve anahtarın arka planda erişilebilirliği ayrı ayrı denenir. Tam otomatikleştirilemiyorsa kısa bir elle kontrol listesi doğrulama dosyasına işlenir (hangi cihaz, hangi işletim sistemi sürümü, sonuç, tarih).
- Mock'la doğrulanamayan her şey (bildirim ulaşması, arka plan davranışı, cihaza özgü izinler) bu kapıda sınanır; hızlı katmanda yalnızca mock'lu testler çalışır.

## Tam QA nasıl çalıştırılır (CI/CD yok, laptop CI sunucusu)

0. Her kabul kriterinin kimliği (`E01-K1`) ve onu kanıtlayan testin adında/yorumunda aynı kimlik olmalı; testler JUnit XML üretmeli (`JUNIT_GLOB`, `scripts/qa.conf`). Kanıt tablosunu betik bu çıktıdan doldurur.
1. Projede tek komut vardır: `scripts/full_qa.sh`. Komutlar `scripts/qa.conf` dosyasında projeye göre tanımlanır. Sırası: kod kontrolü -> format -> import temizliği -> derleme -> unit -> sözleşme -> entegrasyon -> regresyon -> ekran testleri -> DB doğrulama -> duman testi -> gizli bilgi taraması -> bağımlılık taraması.
2. Epik bitince kodu dondur: `scripts/full_qa.sh --freeze <epik>` komutu `epic-<epik>-rc` etiketini (tekrar koşulursa `-rc2`, `-rc3`) yerel olarak atar, ayrı bir worktree açar ve tam QA'yı o dondurulmuş kopyada başlatır. Ana çalışma dizinindeki yeni değişiklikler testi bozmaz. Çalışma ağacı değişiklikleri commit edilmiş olmalıdır.
3. Tam QA arka planda koşar ve raporu `logs/qa/<epik>.md` dosyasına yazar (adım, süre, hata özeti, sonuç: GREEN veya RED). Ayrıntılı çıktılar aynı klasördeki `.log` dosyalarındadır.
4. QA koşarken kullanıcı sonraki epiğe geçebilir. Sonraki epiğin kodu yalnızca ana dizinde değişir.
5. Rapor bitince:
   - YEŞİL: `python3 scripts/dogrula.py kapat <epik>` çalıştır. Betik elle kriterleri sana sorar, kanıtı ve raporu denetler; geçerse epik dosyada `completed` olur, kanıt dosyaları (`kanit.json`, `verification.md`) kapanış PR'ıyla commit edilir. Kapı geçmeden epiği kapatma. Sonra worktree'yi sil (`git worktree remove --force ../.qa-worktrees/<etiket>`), etiketi koru. Etiketi uzak depoya göndermek kullanıcı onayı ister. Epik birleşip kapandıktan sonra `scripts/temizle.sh` ile (listele, onay al, uygula) geçici dalları, worktree'leri ve imajları temizle.
   - KIRMIZI: epiği yeniden aç, hataları alt iş olarak ekle, düzeltmeleri yap, tam QA'yı tekrar koştur.

## Duman testi (iskelet)
Projenin en başında tek bir ince uçtan uca akış kur ve her epik sonunda koştur. Örnek: uygulama açılır -> mesaj gönderilir -> server alır -> diğer cihazda görünür. Süresi dakikalar sürmemeli. Her epikte aynı hat genişler.

## Deneme sonucu (20 iterasyon, 11 tohumlanmış hata)
Küçük bir örnek projede denendi: 11 hatanın 11'i yakalandı, 0 hata kaçtı. 4'ü hızlı katmanda (gereksiz import, mock sapması, sabit nonce, TTL birim hatası), 7'si epik kapısında yakalandı. Epik kapısında yakalananlar epiğin 0-4 iterasyon gerisinden çıktı. Bu 7 hatanın çoğu yukarıdaki ucuz testlerle hızlı katmanda yakalanabilirdi; bu yüzden maliyete göre sınıflandırma kuralı eklendi. Ayrıntılar: [Deneme sonuçları](../../docs/qa/deneme-sonuclari.md).

## Bitti tanımı
Her proje için başlangıçta yaz: "Şu N senaryo çalışırsa ilk sürüm tamamdır." Mükemmeliyetçi QA projeyi bitirmesin; ilk sürüm kriterleri yeşilse yayına çık, geri kalanı sonraki epiklere bırak.

## Yeni projede doldurulacak profil

```
Proje:
Risk seviyesi (düşük/orta/yüksek):
Epik azami süresi:
Kritik çekirdek (her değişiklikte test): 
Hızlı katman komutu:
Sözleşme testi komutu:
Tam QA komutu (scripts/full_qa.sh --freeze <epik>):
Duman testi senaryosu:
İlk sürüm için bitti tanımı (N senaryo):
```

## Çalışma talimatı (Claude için)
- Alt işi bitirirken Katman 1 ve 2'yi çalıştır, yeşil değilse bitti deme.
- Epik biterken Katman 3'ü yukarıdaki dondurulmuş kopya akışıyla arka planda başlat, raporu bekleme; kullanıcıya rapor yolunu ver.
- Rapor kırmızıysa nedeni özetle, düzeltme alt işlerini öner.
- Doğrulama tablosunu ve kanit.json'u elle yazma; `dogrula.py` üretir. Elle kriter cevabını kullanıcıdan almadan asla evet yazma.
- Kullanıcı açıkça istemedikçe Katman 3 testlerini alt iş bazında koşturma.
