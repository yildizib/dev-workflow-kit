# Güvenlik yönergesi

Kapsam: şu an yalnızca kendi kodum. Müşteri verisi tutulmuyor. Müşteri verisi kuralları, ilk müşteri verisi geldiğinde eklenecek (bölüm 5).

## 1. Gizli bilgiler

- Anahtar, token, parola ve özel anahtar koda ve repoya **asla** girmez.
- `.env` ve benzeri dosyalar `.gitignore` içindedir. Depoda yalnızca değerleri boş bir `.env.example` bulunur.
- Gizli bilgiler ortam değişkeninden veya sistemin anahtar kasasından okunur.
- Commit öncesi gizli bilgi tarayıcı çalışır (örnek: `gitleaks`). Bulgu varsa commit durur.
  ```
  gitleaks protect --staged
  ```
- Commit öncesi tarama git hook'u ile zorlanır (`scripts/hooks/pre-commit`, `scripts/hooks-kur.sh`).
- `gh` ve `glab` kimlik bilgileri araçların kendi anahtar kasasında kalır; token koda, betiğe veya `.env` dosyasına kopyalanmaz.
- Bir gizli bilgi bir kez uzak depoya gittiyse **yanmış sayılır.** Silmek yetmez: hemen iptal et ve yenisini üret. Sonra geçmişi temizleme işini düşün.

## 2. Bağımlılıklar

- Bağımlılık sürümleri sabitlenir (kilit dosyası depodadır).
- Bilinen açık taraması **her epik sonunda tam QA'nın bir adımı** olarak koşar. Örnek araçlar: `osv-scanner`, `pip-audit`, `npm audit`, `mvn dependency-check`.
- Yüksek ve kritik açık varsa epik kapanmaz; ya güncellenir ya da gerekçesiyle kabul edilir ve doğrulama dosyasına yazılır.
- Yeni bağımlılık eklerken bakım durumu ve lisansı kontrol edilir.

## 3. Yapay zekâ asistanına verilenler

- Gerçek anahtar, özel anahtar, parola ve token asistana yapıştırılmaz.
- Gerekirse örnek değer veya yer tutucu kullanılır.
- Asistan gizli bilgi içeren dosyaları (`.env`, anahtar dosyaları) okumaz ve çıktıya yazmaz.
- Asistan bir gizli bilgi görürse bunu bildirir ve commit'e girmesini engeller.

## 4. Kontrol listesi

- [ ] `.gitignore` gizli dosyaları kapsıyor
- [ ] `.env.example` var, gerçek değer yok
- [ ] Commit öncesi gizli bilgi taraması açık
- [ ] Bağımlılık taraması tam QA'da çalışıyor
- [ ] Epik sonunda açık bulgu yok veya gerekçeli

## 5. Sonra eklenecekler

Müşteri verisi geldiğinde bu yönergeye şunlar eklenir: veri sınıflandırması, kişisel veriyi asistana vermeme kuralı, kayıt ve silme politikası, erişim yetkileri.

## 6. Claude için talimat

- Koda, testlere, örneklere ve komutlara gerçek gizli bilgi yazma; yer tutucu kullan.
- Commit öncesi gizli bilgi taramasını çalıştır; bulgu varsa dur ve bildir.
- Tam QA raporuna bağımlılık taraması sonucunu ekle.
- Bir gizli bilginin repoya gittiğini fark edersen hemen kullanıcıya haber ver ve iptal edilmesi gerektiğini söyle.

İlgili: [Genel QA standardı](../qa/genel-qa-standardi.md) (bağımlılık taraması tam QA'nın parçasıdır), [Git workflow](../workflow/git-workflow.md).
