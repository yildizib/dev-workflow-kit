# Test yapısı: katmanlar, senaryolar, hız ve coverage

Bu yönerge [Genel QA standardı](genel-qa-standardi.md) ve [Epic QA Gate](../../skills/epic-qa-gate/SKILL.md) ile birlikte çalışır. Onlar *ne zaman* sorusunu cevaplar; bu yönerge *hangi test ve ne kadar* sorusunu.

## 1. Katmanlar (piramit)

Altta çok sayıda hızlı ve küçük test, üstte az sayıda yavaş ve büyük test.

| Katman | Testler | Ne zaman koşar |
|---|---|---|
| Her değişiklik | format, derleme (değişen modül), gereksiz import, unit testler, küçük entegrasyonlar (iki parça birlikte, örn. uygulama ve veritabanı), mock'lu testler | Her değişiklikte, saniyeler |
| Alt iş kapısı | sözleşme testi (istemci ve sunucu aynı şeyi mi konuşuyor) + etkilenen yerlerin testleri | Alt iş bitince |
| Epik kapısı (tam QA) | epiğin etiketli senaryoları, küçük duman seti, tam entegrasyon, ekran testleri, coverage eşiği, tarama adımları | Epik bitince, dondurulmuş kopyada arka planda |
| Sürüm öncesi | tam uçtan uca set, gerçek dış servisler (push gibi) bir kez | `release/<sürüm>` dalında |

**Kural:** Bir hata üst katmanda yakalanırsa, aynısını alt katmanda yakalayan küçük bir test eklenir. Böylece hatalar zamanla hep daha ucuz katmanda yakalanır. Maliyete göre yerleştirme kuralı: [genel QA standardı, bölüm 4](genel-qa-standardi.md).

## 2. Senaryolar (davranış odaklı testler)

Ana akışlar, kullanıcının gözünden baştan sona bir senaryo olarak yazılır ("Verilen şu durumda, şunu yapınca, şu olur"). Araç zorunlu değildir: Cucumber/Gherkin gibi bir araç kullanabilirsin, ama küçük ve orta projede sade test adları yeterlidir ve bakımı çok daha hafiftir.

- **Hangi akışlar:** yanlış çalışırsa en pahalıya patlayanlar: para, güvenlik, ana kullanıcı yolculuğu. Küçük ve orta projede toplam **3-5 senaryo**. Riske göre ayarla (şifreli mesajlaşmada fazla, not uygulamasında neredeyse hiç).
- **Kabul kriterine bağlı:** Her senaryo bir kriter kimliği taşır (`E03-K1`). Test adı örneği: `test_E03_K1_giris_yapan_kullanici_mesaj_gonderir_karsi_taraf_gorur`. Betik senaryoyu bu kimlikle kriterine bağlar ([planlama yönergesi](../workflow/planlama-ve-takip.md)).
- **Kullanıcı dilinde:** Ekran, fonksiyon veya sınıf adı değil, kullanıcının yaptığı şey.
- **Tek şey kanıtlar:** Uzun maceralar yazma; bir senaryo bir davranışı kanıtlar.
- **Mutlu yol yetmez:** Her kritik akış için en az bir hata senaryosu (yanlış şifre, ağ kesilmesi, süresi dolmuş anahtar).
- Ağır araç, senaryo sayısı artıp sade adlar yetmediğinde düşünülür. Kimlik etiketi ve kanıt tablosu aynı kalır.

## 3. Hız: yavaşlamadan uçtan uca

Uçtan uca testler yavaştır ve bazen sebepsiz kırılır; sayıları az tutulur ve geliştirme akışını bloke etmez (zaten epik sonunda, arka planda koşar).

- **Epikte tam set yerine hedefli set:** O epiğin etiketli senaryoları (`$EPIC` ortam değişkeni ile filtrelenir) ve küçük duman seti koşar. Tam uçtan uca set yalnızca sürüm öncesi.
- **Paralel koş** (aracın paralel seçeneğiyle) ve gerekirse **ilk hatada dur**: `scripts/qa.conf` içinde `FAIL_FAST=1`. Rapor hemen çıkar, geri kalan beklenmez.
- **Dış bağımlılıkları sahtele:** Push bildirimi, ödeme, e-posta gibi servisler normalde sahte (fake/stub) servisle test edilir; gerçeği yalnızca sürüm öncesi bir kez denenir. En büyük zaman kazancı budur.
- **Konteynerleri hazır tut:** Her koşuda sıfırdan kurma; hazır imaj ve önceden ısıtılmış ortam kullan. Geçici imajlar iş bitince [temizlik adımında](../workflow/git-workflow.md) silinir.

## 4. Coverage eşiği

Coverage kodun çalıştırıldığını gösterir, doğru test edildiğini göstermez; boş testlerle şişirilebilir. Bu yüzden **ek bir kapıdır, kanıtın yerine geçmez.** Kanıt yine kimlikli testlerdir.

- **Değişen ve yeni yazılan koda %80** (tüm projeye değil; eski koda zorlarsan ilk gün kırmızı olur ve kapı anlamsızlaşır). Araç örnekleri: `diff-cover` (Python/genel), `jacoco` + `diff-cover`, Codecov'suz yerel yöntemler.
- **Kritik çekirdeğe %90** (şifreleme, ödeme hesabı, yetkilendirme; [genel QA standardı, bölüm 5](genel-qa-standardi.md)).
- Eşik `scripts/qa.conf` içindeki `COVERAGE_CMD` ile tanımlanır; komut eşik altındaysa sıfırdan farklı çıkış kodu vermelidir (örn. `pytest --cov --cov-fail-under=80`, `diff-cover coverage.xml --fail-under=80`). Tam QA'da `coverage` adımı olarak koşar, kırmızıysa rapor kırmızıdır.
- Asistan eşiği geçmek için anlamsız test yazmamalıdır; bu bir ihlaldir. Öz-incelemede yeni testlerin gerçekten davranış doğruladığına bakılır.

## 5. Claude için talimat

- Yeni davranış için önce alt katmanda (unit, küçük entegrasyon) test yaz; ana akışsa kimlikli senaryo ekle.
- Her kritik akışa en az bir hata senaryosu yaz.
- Üst katmanda bulunan hatanın alt katman karşılığı testini ekle.
- Coverage için anlamsız test yazma; eşik altındaysa eksik davranışı test et.
- Uçtan uca testi alt iş bazında koşturma; epik kapısına ve sürüm öncesine bırak.
