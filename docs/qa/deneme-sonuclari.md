# Epic QA Gate deneme sonuçları

Skill gerçekten işe yarıyor mu diye küçük bir örnek projede 20 iterasyon boyunca denendi. Kısa cevap: süreç mekanik olarak çalışıyor, tohumlanan 11 hatanın 11'i yakalandı ve hiçbiri sona kalmadı. Ama bu bir oyuncak proje; süre kazancının gerçek büyüklüğü gerçek projede ölçülmeli.

## Ne denendi

- **Proje:** küçük bir uçtan uca şifreli mesajlaşma sistemi (Python, sunucu, istemci, SQLite, sözleşme şeması). Kriptografi oyuncak düzeyindedir, güvenlik iddiası yoktur.
- **20 iterasyon**, her biri bir alt iş (anahtar kaydı, uçtan uca şifreleme, okundu işareti, sayfalama, limit, yetki, TTL ve diğerleri). 5'er iterasyonluk 4 epik.
- **11 tohumlanmış hata**, farklı sınıflardan: gereksiz import, commit unutma (2 kez), mock sapması, sunucuda eksik HTTP metodu, sabit nonce, sınır değer, sayfalama imleci, limitin yanlış anahtarla tutulması, GET'te yetki atlama, TTL birim hatası.
- **İki yöntem karşılaştırıldı:**
  1. *Baz çizgi:* her iterasyonda tam QA, hata bulunursa hemen düzelt.
  2. *Skill:* her iterasyonda yalnızca hızlı katman (format, import, unit, mock, sözleşme). Epik bitince kod etiketlenip ayrı bir dizine dondurulur, tam QA arka planda çalışır; ana dizinde bir sonraki iterasyonlara devam edilir. Rapor kırmızıysa hatalar düzeltilir. Sonda tam QA tekrar çalışır.

## Sonuçlar

| Ölçü | Baz çizgi | Skill |
|---|---|---|
| Yakalanan hata | 11 / 11 | 11 / 11 |
| Sona kalan hata | 0 | 0 |
| Beklenmeyen alarm | 0 | 0 |
| Seni bekleten süre (toplam) | 32.9 sn | 9.3 sn |
| Arka planda koşan süre | 0 | 4.1 sn |
| Tek koşunun süresi | 1.07 sn (tam QA) | 0.32 sn (hızlı katman) |

Skill ile bekleme süresi yaklaşık 3.6 kat azaldı. Bu oran bu küçük projede tam QA'nın sadece bir saniye sürmesinden kaynaklanıyor. Tam QA'nın dakikalar veya saatler sürdüğü gerçek projede kazanç bundan çok daha büyük olur. Ama tersi de geçerli: hızlı katman yeterince hızlı değilse kazanç küçülür.

## Hatalar nerede yakalandı

"Gecikme", hatanın girildiği iterasyon ile yakalandığı iterasyon arasındaki farktır. Hızlı katmanda yakalananlar 0 gecikmeli, epik kapısında yakalananlar epiğin sonunu bekler.

| Hata no | Hata | Baz çizgi | Skill: nerede | Skill: ne zaman | Gecikme (iterasyon) |
|---|---|---|---|---|---|
| 3 | Kayıt eklerken commit unutulmuş | 4. iterasyon | epik kapısı | 5. iterasyon | 2 |
| 4 | Kullanılmayan import | 4. iterasyon | hızlı katman | 4. iterasyon | 0 |
| 6 | Mock, şemadaki metin yerine sayı id döndürüyor | 6. iterasyon | hızlı katman | 6. iterasyon | 0 |
| 8 | Gerçek sunucuda PUT metodu yok | 8. iterasyon | epik kapısı | 10. iterasyon | 2 |
| 10 | İstemci sabit nonce kullanıyor | 10. iterasyon | hızlı katman | 10. iterasyon | 0 |
| 12 | Okundu işaretinde commit unutulmuş | 12. iterasyon | epik kapısı | 15. iterasyon | 3 |
| 14 | Boyut limitinde sınır değeri yanlış | 14. iterasyon | epik kapısı | 15. iterasyon | 1 |
| 15 | Sayfalama imleci bir mesajı atlıyor | 15. iterasyon | epik kapısı | 15. iterasyon | 0 |
| 16 | Limit gönderen yerine yola göre tutuluyor | 16. iterasyon | epik kapısı | 20. iterasyon | 4 |
| 18 | GET isteklerinde yetki kontrolü yok | 18. iterasyon | epik kapısı | 20. iterasyon | 2 |
| 19 | TTL hesabında milisaniye ve saniye karışmış | 19. iterasyon | hızlı katman | 19. iterasyon | 0 |

- Hızlı katman 4 hatayı, epik kapısı 7 hatayı yakaladı. Yani hızlı katman tek başına yetmedi: hataların yarısından fazlası epik kapısına kaldı. Epik kapısı olmasaydı bu 7 hata sona kalırdı.
- Epik kapısında yakalanan hatalar ortalama 2.0 iterasyon, en fazla 4 iterasyon geriden çıktı. 5 iterasyonluk epiklerde bu kabul edilebilir bir geri dönüş maliyeti oldu.
- Her kapıda ana dizin birkaç iterasyon ilerlemişti (7, 13, 18, 20. iterasyonda sonuç okundu), ama rapor her seferinde etiketlenen koda ait çıktı. Dondurulmuş kopya kuralı çalıştı.

## Çıkarımlar

1. **Kapılar gerçekten gerekli.** Commit unutma, eksik HTTP metodu gibi hatalar yalnızca gerçek sunucu ve ayrı bir veritabanı bağlantısıyla görünüyor. Mock'lu hızlı testler bunları göremiyor.
2. **Sözleşme testi işe yaradı.** Mock'un sayı yerine metin döndürmesi gibi sapmayı alt iş içinde, 0 gecikmeyle yakaladı.
3. **Ucuz testleri hızlı katmana taşı.** Epik kapısında yakalanan hataların çoğu (sınır değer, sayfalamayı baştan sona gezme, ikinci bağlantıyla kalıcılık kontrolü, kullanıcı bazlı limit, GET'te yetki) saniyeler süren testlerle de yakalanabilirdi. Skill'e "testi türüne göre değil maliyetine göre sınıflandır" kuralı eklendi.
4. **Arka plan QA'da dondurmak şart.** Ana dizin ilerlerken testin kendi etiketli kopyasında koşması, sonuçların karışmamasını sağladı.

## Sınırlar

- Hataları ben tohumladım ve testleri ben yazdım. Gerçek hayatta bilmediğin hatalar olacak; bu deneme sürecin mekaniğini doğruluyor, bilinmeyen hataları ne kadar bulacağını ölçmüyor.
- Hangi katmanın hangi hatayı yakaladığı test yazma tercihlerime bağlı. Başka bir testle sonuç değişir.
- Tek koşu, tekrar yok. Süreler bu makineye ait ve küçük proje için.
- Küçük bir proje ve tek dil (Python). Mobil ekran testleri ve gerçek push bildirimi denenmedi.

## Skill'e yapılan değişiklikler

- Test sınıflandırması test türüne değil maliyete göre yapılır kuralı ve ucuz testlerin listesi eklendi.
- Deneme sonuçları özeti eklendi.
- Genel QA standardıyla bağlantı eklendi.
