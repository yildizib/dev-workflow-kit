# Mimari karar kayıtları (ADR)

Neden şu veritabanını, şu yapıyı, şu kütüphaneyi seçtin? Bir paragrafla yaz. Altı ay sonra kendine teşekkür edersin; yapay zekâ asistanı da kararı yeniden tartışmak yerine kayda bakar.

## Ne zaman yazılır

- Geri dönüşü pahalı bir teknoloji veya yapı seçimi yapıldığında (veritabanı, dil, çatı, mesajlaşma yöntemi, şifreleme tasarımı, anahtar değişimi).
- İki makul seçenekten biri seçilip diğeri bilerek bırakıldığında.
- Daha önce verilmiş bir karar değiştirildiğinde (eski kayıt silinmez, "değiştirildi" olarak işaretlenir).

Küçük, kolay geri alınır kararlar için kayıt gerekmez.

## Nasıl yazılır

- Dosya: `docs/architecture/adr/NNNN-kisa-baslik.md` (NNNN sıralı numara).
- Şablon: `docs/architecture/adr/0000-sablon.md`. Kısa tut: bir sayfayı geçmesin.
- Durum: `önerildi`, `kabul edildi`, `değiştirildi (yerine NNNN)`.
- Karar bir issue'dan doğduysa kayıtta issue numarası geçer; kararı uygulayan PR kayda bağlanır.

## Claude için talimat

- Tasarım yaparken önemli bir seçimle karşılaşırsan ADR taslağı öner; kullanıcı onaylarsa yaz.
- Bir işe başlamadan önce ilgili ADR'lere bak; kararla çelişen bir şey öneriyorsan bunu açıkça söyle.
