# Planlama ve takip yönergesi

Gerçek kaynak **yerel dosyalardır.** GitHub (veya GitLab) issue'ları onların yansımasıdır. Asistan dosyaları kendisi günceller. Her epiğin bir **doğrulama dosyası** vardır: "bu iş gerçekten bitti mi" sorusunun kanıtlı cevabı orada durur.

## 1. Klasör yapısı

```
plan/
  epics/
    E01-mesajlasma/
      epic.md             amaç, kapsam, alt işler, durum
      kanit.json          kanıt verisi (betik yazar, elle düzenlenmez)
      verification.md     izlenebilirlik tablosu (kanit.json'dan betik üretir)
      tasks/
        T01-anahtar-kaydi.md
        T02-uctan-uca-sifreleme.md
```

`plan/DURUM.md` (git'e girmeyen tek sayfalık güncel durum) bu klasörün yanında durur, bkz. bölüm 7. Numaralar epik içinde sıralıdır. Dosya adlarında Türkçe karakter ve boşluk kullanılmaz.

## 2. Epik dosyası (`epic.md`)

```
---
id: E01
baslik: Mesajlaşma çekirdeği
durum: in_progress        # created | in_progress | blocked | completed
issue: 40                 # GitHub issue numarası
---
## Amaç
...
## Kapsam dışı
...
## Alt işler
- T01 anahtar kaydı (#41)
- T02 uçtan uca şifreleme (#42)
## Bitti tanımı
Aşağıdaki kabul kriterlerinin hepsi doğrulama dosyasında yeşil.
```

## 3. Alt iş dosyası (`tasks/Txx-*.md`)

```
---
id: T02
epik: E01
baslik: Uçtan uca şifreleme
durum: in_progress
issue: 42
dal: feature/42/uctan-uca-sifreleme
pr:
---
## Amaç
Tek cümle.
## Kabul kriterleri
- E01-K1: A kullanıcısının şifrelediği mesajı yalnızca B çözebilir.
- E01-K2: Aynı metin iki kez gönderilince şifreli metin farklıdır.
- E01-K3 [elle]: Hata mesajı kullanıcıya anlaşılır görünür.
## Kapsam dışı
...
## Notlar
...
```

Kabul kriterleri ölçülebilir ve test edilebilir yazılır. "İyi çalışsın" kriter değildir.

**Kriter kimliği:** `E01-K1` biçimindedir (epik no + `K` + sıra) ve epik içinde benzersizdir. Alt iş dosyasına satır başı `- E01-K1: ...` diye yazılır. Otomatik testle kanıtlanamayan kriter `[elle]` ile işaretlenir: `- E01-K3 [elle]: ...`. Elle kriterler az olmalıdır; mümkünse test edilebilir hale getir.

**Testi kriterle bağlama:** Kriteri kanıtlayan testin adına veya yorumuna kimlik yazılır: `test_E01_K1_baska_kullanici_cozemez` veya `# kanıtlar: E01-K1`. Betik testleri bu etiketten bulur. Bir kriteri birden çok test kanıtlayabilir. Issue yazma kuralları: [issue-yazma.md](issue-yazma.md).

## 4. Doğrulama dosyası (betik üretir)

Epik klasöründeki `verification.md`, her kabul kriteri için bir satır içeren izlenebilirlik tablosudur. **Elle doldurulmaz ve asistan tarafından yazılmaz.** Kaynağı `kanit.json`dur; ikisini de `scripts/dogrula.py` üretir:

| Kriter | Alt iş | Tür | Kanıtlayan test | PR | Sonuç | Tarih |
|---|---|---|---|---|---|---|
| E01-K1 A yalnızca B çözer | T02 | otomatik | `test_E01_K1_baska_kullanici_cozemez` | #51 | YESIL | 2026-12-19 13:37 |
| E01-K3 Hata mesajı anlaşılır | T02 | elle | senin cevabın | #51 | YESIL | 2026-12-19 13:40 |

Nasıl dolar:
- **Otomatik kriterler:** Tam QA koşarken `full_qa.sh`, testlerin JUnit XML çıktısını okur, kimlik etiketli testleri kriterlere bağlar ve sonucu yazar. Test geçtiyse YESIL, kaldıysa KIRMIZI; test yoksa, koşmadıysa veya atlandıysa BOS. Yani "yeşil" sözünü asistan değil, test koşusu verir.
- **Elle kriterler:** Epik kapatılırken `dogrula.py kapat <epik>` sana evet/hayır diye sorar ve cevabı tarihle kendisi yazar. Terminal yoksa (asistan çalıştırıyorsa) soruları listeler; sen sohbette cevap verince asistan `dogrula.py onay E01-K3 evet` ile kaydeder. Cevap vermediğin kriter BOS kalır.
- **Kanıt dosyalarını commit etmek:** Tam QA dondurulmuş kopyada koşar ama kanıtı ana çalışma dizinine yazar. `kanit.json` ve `verification.md` bir kapanış PR'ında commit edilir (dal `feature/<epik-issue-no>/kapanis`).

Kurallar:
- **BOS veya KIRMIZI satır varsa epik kapanmaz.** Kapı: `scripts/dogrula.py kapat <epik>`.
- Bir otomatik kriteri kanıtlayan test yoksa önce test yazılır; sonra tam QA yeniden koşar.
- Tam QA'dan sonra kod değişirse kanıt geçersizdir; kapı bunu yakalar (etiketten sonra kod farkı varsa hata verir).
- Ham tam QA raporu `logs/qa/<epik>.md` yerelde kalır (git'e girmez); tabloda sonuç, etiket, commit ve tarih kalıcıdır.

Bu tablonun amacı: "özellik çalışıyor mu" sorusuna hatırlayarak değil, dosyaya bakarak cevap vermek ve kanıtı yazan kişiyi işi yapan kişiden ayırmak.

## 4b. Denetim betiği

`python3 scripts/dogrula.py denetle` plan dosyalarını denetler ve bayrakları listeler (`logs/qa/denetim.md`). Bakar: alt işte issue numarası, dal adının kurala ve issue no'ya uyması, completed alt işte PR, her kriterin kimliği ve etiketli testi, kanıt satırının varlığı ve sonucu, `plan/DURUM.md` güncelliği, geçerli dal adı. `--kati` ile HATA varsa çıkış kodu 1 olur. Epik kapatırken aynı denetim katı çalışır (alt işlerin completed olması, rapor ve etiketin eşleşmesi dahil). Denetim dosyalardaki iddiaya ve izlere bakar; testi gerçekten yazan ve koşan yine test koşusudur.

## 5. Akış

1. **Plan:** İş konuşulur, epik ve alt işler dosya olarak yazılır. Kabul kriterleri dahil.
2. **Issue:** Her epik ve alt iş için issue açılır (kullanıcı onayıyla); numaralar dosyalara geri yazılır.
3. **Dal:** Dal adı alt iş issue numarasından türer ([Git workflow yönergesi](git-workflow.md)).
4. **Uygulama:** Her değişiklikte [Genel QA standardı](../qa/genel-qa-standardi.md). Durum `in_progress`.
5. **Alt iş bitişi:** Sözleşme testi yeşil, PR birleşti. Durum `completed`, issue kapalı. Doğrulama satırları epik sonunda tam QA ile dolar.
6. **Epik bitişi:** Tam QA koşar, ardından `dogrula.py kapat <epik>` (elle kriterler sorulur, kapı denetlenir). Geçerse epik durumu `completed` olur; kanıt dosyaları kapanış PR'ıyla commit edilir, epik issue'su kapanır (kullanıcı onayıyla).

## 6. Durum eşitleme kuralı

Dosyadaki durum ile issue durumu aynı olmalıdır. Fark görülürse **dosya** doğru kabul edilir ve issue ona göre düzeltilir. Asistan her oturum başında `plan/` altındaki dosyaları issue listesiyle karşılaştırır ve farkı bildirir.

| Dosya durumu | Issue durumu |
|---|---|
| created | açık |
| in_progress | açık, "in progress" etiketi |
| blocked | açık, "blocked" etiketi, nedeni yorumda |
| completed | kapalı |

## 7. Oturum devri

Plan işin tamamını, `plan/DURUM.md` yalnızca şu anı taşır. Oturum başı ve sonu kuralları: [oturum-devri.md](oturum-devri.md).

## 8. Claude için talimat

- Plan çıkınca önce dosyaları yaz, sonra issue aç; numaraları dosyalara geri yaz.
- Görev dosyalarının durumunu kullanıcıdan istemeden kendin güncelle. **Doğrulama dosyasını ve kanit.json'u elle yazma;** onları yalnızca `dogrula.py` üretir.
- Kabul kriterlerini `E01-K1` kimliğiyle yaz; kanıtlayan teste kimliği ekle.
- Oturum başında `python3 scripts/dogrula.py denetle` çalıştır ve bayrakları kısaca bildir.
- Doğrulama dosyasında BOS veya KIRMIZI satır varken epiğe "bitti" deme; eksik satırları listele.
- Elle kriterleri kullanıcıya sor (`dogrula.py sor`); cevabını `dogrula.py onay` ile kaydet. Kullanıcı söylemeden asla evet yazma.
- Issue açma ve kapatma uzak sistemi etkiler: kullanıcının onayıyla yap.
