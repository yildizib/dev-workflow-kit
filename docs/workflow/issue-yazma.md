# Issue yazma yönergesi

Her iş bir issue ile başlar. İyi bir issue, işin nerede biteceğini baştan söyler. Yapay zekâ asistanıyla çalışırken de net issue, net kod demektir.

## Zorunlu bölümler

1. **Amaç:** Tek cümle. Neden bu iş yapılıyor?
2. **Kabul kriterleri:** Ölçülebilir ve test edilebilir maddeler. "İyi çalışsın" kriter değildir. Her kriterin kimliği vardır (`E01-K1`; epik no + K + sıra) ve doğrulama dosyasında ([planlama yönergesi](planlama-ve-takip.md)) bir satır olur. Otomatik test edilemeyenler `[elle]` ile işaretlenir.
3. **Kapsam dışı:** Bu issue'da bilerek yapılmayacaklar. İş büyümesini engeller.

## İsteğe bağlı bölümler

- **Bağlam:** İlgili issue, karar kaydı, doküman bağlantıları.
- **Notlar:** Teknik ipuçları, riskler, bağımlılıklar.

## Kurallar

- Başlık eylemle başlar ve işi anlatır: "Mesaj listesine sayfalama ekle".
- Bir issue bir alt işe karşılık gelir. Birkaç günü aşıyorsa böl.
- Issue numarası görev dosyasına yazılır, dal adı ve commit mesajları bu numarayı taşır ([Git workflow](git-workflow.md)).
- Kabul kriteri sonradan değişirse issue ve görev dosyası birlikte güncellenir.

## Kapsam dışı: örnekler ve nedenleri

Kapsam dışı maddesi, "yapılabilir ama bu issue'da yapılmayacak" şeyleri yazar. Tipik örnekler:

| Kapsam dışı örneği | Neden |
|---|---|
| Yan yola sapan yeniden düzenleme (refactor) | Farkı büyütür, hata arayan kişiyi yanıltır. Ayrı issue olur. |
| Performans iyileştirmesi | Önce doğru çalışsın. Ölçüm olmadan iyileştirme tahmindir. |
| Yeni özellik fikri ("şunu da ekleyelim") | Kabul kriterlerini sessizce büyütür. Fikir yeni issue olur. |
| Arayüz cilası ve görsel ince ayar | İşlevsel iş bittikten sonra ayrı değerlendirilir. |
| Eski verinin taşınması (migration) | Riski ayrıdır, kendi testi ve geri dönüş planı gerekir. |
| Aynı hatanın başka modüllerde aranması | Bu issue'da düzeltilen yerle sınırlı kalır; bulunanlar yeni issue olur. |
| Dokümantasyon sitesi veya geniş yazım işleri | İş kodunu geciktirir. Kısa kod notu dışındakiler ayrı iştir. |

Kural: iş sırasında kapsam dışı bir şey bulursan yapma, yeni issue aç ve bu issue'ya bağla.

### Örnek issue

```
Başlık: Mesaj listesine sayfalama ekle

## Amaç
Mesaj listesi uzun olduğunda tüm mesajları tek seferde değil sayfa sayfa getirmek.

## Kabul kriterleri
- [ ] E02-K1: GET /messages `limit` alır (en fazla 100) ve `next` imleci döndürür.
- [ ] E02-K2: İmleci izleyerek tüm sayfalar gezildiğinde hiçbir mesaj atlanmaz veya tekrar etmez.
- [ ] E02-K3: Son sayfada `next` boştur.

## Kapsam dışı
- Sonsuz kaydırma arayüzü (neden: ayrı ekran işi, issue #44)
- Mesaj arama (neden: yeni özellik)

## Bağlam
Karar kaydı: docs/architecture/adr/0003-imlec-tabanli-sayfalama.md
```

## Şablon

GitHub'da `.github/ISSUE_TEMPLATE/gorev.md` olarak hazırdır; yeni issue açarken otomatik görünür. Yerel görev dosyası şablonu: `plan/_templates/task.md`.

## Claude için talimat

- Plan çıkarırken her alt iş için amaç, kabul kriterleri ve kapsam dışı yaz; kabul kriteri olmayan issue açma.
- Belirsiz bir kriter görürsen test edilebilir hale getirmesi için kullanıcıya sor.
