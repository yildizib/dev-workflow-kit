# Genel QA standardı

Bu yönerge her geliştirme değişikliği için geçerlidir. Amaç: her değişiklikte hızlı ve ucuz kontrolleri atlamamak, ağır testleri ise doğru yerde (epik sonunda) koşturmak.

**Tam QA için bağlantı:** epik bazındaki ağır test sürecini [Epic QA Gate yönergesi](../../skills/epic-qa-gate/SKILL.md) anlatır. Bu standart ile o yönerge birlikte çalışır: bu standart her değişikliği, o yönerge epik kapanışını yönetir.

## 1. Her değişiklikte yapılacaklar (sırayla)

1. **Kod kontrolü.** Dilin statik kontrolü (linter, tip kontrolü) değişen dosyalarda çalışır. Hata varsa ilerlenmez.
2. **Formatlama.** Formatter otomatik çalışır ve değişiklik formatlanmış halde commit edilir. Elle format tartışması yapılmaz.
3. **Gereksiz kod temizliği.** Kullanılmayan import, değişken ve ölü kod silinir. Değişiklikle birlikte işe yaramaz hale gelen kod da silinir.
4. **Etki değerlendirmesi (tam derleme değil).** Değişen sembolleri, fonksiyonları ve sözleşmeleri kullanan yerler bulunur: çağıranlar, bağımlı modüller, aynı arayüzü uygulayanlar. Bu etkilenen yerler yeniden derlenir ve tip kontrolünden geçirilir. Tüm proje değil, yalnızca değişiklik artı etkilediği yerler.
5. **Hedefli testler.** Yalnızca değişikliğin ve etkilediği yerlerin testleri çalışır: unit testler ve mock'lu testler. Yeni davranış veya hata düzeltmesi varsa bunun için bir test eklenir veya güncellenir. Bir hata düzeltmesi, o hatayı önceden yakalayacak bir test olmadan bitmiş sayılmaz.
6. **Kriter kimliği.** Kabul kriterini kanıtlayan teste kimliği yaz (`test_E01_K1_...` veya `# kanıtlar: E01-K1`). Etiketsiz test kriteri kanıtlamış sayılmaz.
7. **Sonuç kaydı.** Hangi kontrollerin çalıştığı ve sonucu commit veya iş notuna yazılır. Yeşil değilse iş bitmemiştir.

## 2. Alt iş bitince

- Yukarıdaki 1-5 adımları yeşil olmalı.
- **Sözleşme testi** yeşil olmalı: aynı API veya veri tanımından hem istemci mock'u hem gerçek sunucu cevabı doğrulanır. Mock ile gerçek arasındaki sapma burada yakalanır.

Bu iki şart sağlanınca alt iş bitmiştir.

## 3. Epik bitince

Epik bitince tam QA çalışır. Ayrıntılar, komutlar, kodu dondurma ve arka planda koşturma kuralı için [Epic QA Gate yönergesine](../../skills/epic-qa-gate/SKILL.md) bakın. Özet:

- Tam derleme, tüm unit ve entegrasyon testleri, regresyon, tüm ekranların işlevsel testleri.
- Ekrandan girilen verinin veritabanında doğrulanması.
- Dondurulmuş kopyada, arka planda çalışır; yeşilse epik kapanır, kırmızıysa hatalar alt iş olarak geri açılır.

## 4. Hangi test nereye girer: maliyete göre karar ver

Katmanlar, senaryolar, hız ve coverage için [Test yapısı](test-yapisi.md). Test türü değil, test süresi belirler. Saniyeler süren her test hızlı katmanda (adım 5) çalışır. Örnekler:

- Sınır değer testi (limitin tam üstü ve altı)
- Sayfalamayı baştan sona gezen test
- Veriyi yazan bağlantıdan farklı bir bağlantıyla dosya veritabanından geri okuma (commit unutulmasını yakalar)
- Kaynak bazlı kural testi: bir kullanıcının limiti diğerini etkilememeli, GET istekleri de yetkiye tabi olmalı

Yalnızca yavaş veya dış dünyaya bağlı testler (gerçek ağ, gerçek push bildirimi, cihaz) epik kapısına bırakılır.

## 5. Kritik çekirdek

Yanlış çalışırsa en pahalıya patlayan kod (şifreleme, ödeme hesabı, yetkilendirme) epik sonunu beklemez. Her değişiklikte, sabit test vektörleriyle çalışan unit testlerle korunur.

## 6. Değişiklik bitti kontrol listesi

- [ ] Statik kontrol temiz
- [ ] Format uygulanmış
- [ ] Kullanılmayan import ve ölü kod yok
- [ ] Etkilenen yerler yeniden derlendi ve kontrol edildi
- [ ] Değişiklik ve etkileri için testler yeşil
- [ ] Yeni davranış veya düzeltme için test var ve kriter kimliğini taşıyor (E01-K1)
- [ ] (Alt iş kapanırken) sözleşme testi yeşil
- [ ] (Epik kapanırken) tam QA raporu yeşil, coverage eşiği geçti
- [ ] (Birleşme sonrası) `scripts/temizle.sh` ile geçici şeyler temizlendi (onayla)

## 7. Projeye uyarlama

Bu standart her projede aynıdır, yalnızca komutlar projeye göre değişir. Her yeni projede aşağıyı doldurun:

```
Statik kontrol komutu:
Format komutu:
Etkilenen modülleri bulma yöntemi (bağımlılık grafiği):
Etkilenen modülleri derleme komutu:
Hedefli test komutu:
Sözleşme testi komutu:
Tam QA komutu (epik kapısı, scripts/full_qa.sh --freeze <epik>):
Gizli bilgi tarama komutu:
Bağımlılık tarama komutu:
```

## 8. Claude için talimat

- Kriteri kanıtlayan teste kriter kimliğini yaz.
- Her kod değişikliğinden sonra 1-5. adımları çalıştır; yalnızca değişen dosyaları ve etkilediği yerleri hedefle.
- Kırmızı sonuç varsa devam etme, önce düzelt.
- Alt iş kapanırken sözleşme testini çalıştır.
- Epik kapanırken tam QA'yı Epic QA Gate yönergesine göre başlat; sonucu beklemeden raporun yolunu ver.
- Tam QA'yı alt iş bazında çalıştırma, kullanıcı açıkça istemedikçe.
