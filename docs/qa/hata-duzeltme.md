# Hata düzeltme yönergesi

Bir hata düzeltmesi, o hatayı önceden yakalayacak bir test olmadan bitmiş sayılmaz. Amaç: hatanın geri gelmediğini hatırlayarak değil, testle bilmek.

## Adımlar

1. **Issue aç.** Hata da bir issue'dur ([issue yazma](../workflow/issue-yazma.md)). Amaç: beklenen davranış. Kabul kriteri: hatanın yeniden üretilemediği durum (`E01-K7: Boş şifreyle giriş reddedilir`). Kapsam dışı: aynı hatanın başka modüllerde aranması (yeni issue olur).
2. **Dal aç:** `feature/<issue-no>/hata-<kisa-aciklama>`. Yayındaki acil hata ise `hotfix/<issue-no>/...` ([git workflow](../workflow/git-workflow.md)).
3. **Önce kırmızı test yaz.** Hatayı yeniden üreten en küçük test. Testin adına kriter kimliğini koy (`test_E01_K7_bos_sifre_reddedilir`). Testi **çalıştır ve kırmızı olduğunu gör.** Kırmızı olmayan test hatayı yakalamıyor demektir.
4. **Düzelt.** Yalnızca hatayı gideren en küçük değişiklik. Yan temizlik ve yeniden düzenleme ayrı issue.
5. **Testi yeşile çevir** ve her değişiklikteki hızlı katmanı koş ([genel QA standardı](genel-qa-standardi.md)). Etkilenen yerleri yeniden değerlendir: aynı kök neden başka yerde de var mı? Varsa yeni issue aç, bu işte düzeltme.
6. **PR öz-incelemesinde** testin gerçekten hatayı yakaladığını doğrula: düzeltme geri alınırsa test kırmızı olmalı.
7. **Kök neden.** Hata çıktısından bir ders varsa (eksik bir test sınıfı, yanlış varsayım) PR açıklamasına bir cümle yaz. Mimari bir karar değiştiyse ADR yaz ([karar kayıtları](../architecture/karar-kayitlari.md)).

## Epik kapısında bulunan hatalar

Tam QA kırmızı çıkarsa her bulgu epik içinde yeni bir alt iş (kendi issue'su ve kabul kriteriyle) olur. Düzeltmeler bittikten sonra tam QA yeniden koşar (`full_qa.sh --freeze` yeni `-rc2` etiketi atar) ve kanıt yeniden üretilir.

## Test hızlı katmana sığıyorsa oraya koy

Hatayı yakalayan test saniyeler sürüyorsa hızlı katmana, yavaş veya dış dünyaya bağlıysa epik kapısına konur ([maliyete göre sınıflandırma](genel-qa-standardi.md)). Deneme projesinde epik kapısında yakalanan hataların çoğu hızlı katmana alınabilecek ucuz testlerle yakalanabilirdi.

## Claude için talimat

- Hata düzeltmeye test yazmadan başlama; önce kırmızı testi göster, sonra düzelt.
- Testi kırmızı görmeden "düzelttim" deme.
- Düzeltme dışı değişiklik yapma; bulduklarını yeni issue olarak öner (açmak için kullanıcı onayı iste).
