# plan/

Gerçek kaynak burasıdır; GitHub issue'ları bunun yansımasıdır. Yeni epik için:

1. `epics/E01-kisa-ad/` klasörü aç.
2. `_templates/epic.md` dosyasını oraya `epic.md` olarak kopyala. `verification.md` ve `kanit.json` kopyalanmaz; tam QA koşunca `scripts/dogrula.py` üretir.
3. Alt işleri `epics/E01-kisa-ad/tasks/` altına `_templates/task.md` ile yaz.

`plan/DURUM.md` oturumlar arası "nerede kaldık" dosyasıdır; şablonu `_templates/durum.md`, git'e girmez (docs/workflow/oturum-devri.md).

Ayrıntı: docs/workflow/planlama-ve-takip.md
