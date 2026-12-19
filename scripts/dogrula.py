#!/usr/bin/env python3
"""Kanıt ve denetim betiği (yalnızca Python 3 standart kütüphanesi).

Amaç: "bitti" demenin kanıtını insana veya asistana değil, test koşusuna yazdırmak.

  dogrula.py kanit <epik> --etiket ETIKET --commit HASH [--junit 'glob'] [--yaz KOK]
      Test sonuçlarını (JUnit XML) okur, kabul kriterlerine (E01-K1) bağlar,
      epik klasöründeki kanit.json ve verification.md dosyalarını üretir.
      Tam QA betiği (full_qa.sh) bunu kendisi çağırır.
  dogrula.py sor <epik>
      Otomatik test edilemeyen ([elle]) kriterler için sana evet/hayır sorar,
      cevabı tarihle kanit.json'a yazar. Terminal yoksa soruları listeler, çıkış kodu 3.
  dogrula.py onay <KRITER> evet|hayir [--not "..."]
      Senin sohbette verdiğin cevabı asistanın kayda geçirmesi için.
  dogrula.py denetle [--epik E01] [--kati]
      Plan dosyalarını denetler, bayrakları listeler, logs/qa/denetim.md yazar.
      --kati ile HATA varsa çıkış kodu 1.
  dogrula.py kapat <epik>
      Epik kapatma kapısı: sor + kati denetim. Geçerse epic.md durumunu completed yapar.
      Issue'yu KAPATMAZ (uzak sistem, kullanıcı onayı ister).
"""
import argparse, datetime, glob, json, os, re, subprocess, sys
import xml.etree.ElementTree as ET

KOK = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ID_RE = re.compile(r"^E\d+-K\d+$")
KRITER_RE = re.compile(
    r"^\s*[-*]\s*(?:\[[ xX]\]\s*)?(E\d+-K\d+)\s*(?:\[(elle|otomatik)\])?\s*:\s*(.+?)\s*$", re.I)
DAL_RE = re.compile(r"^feature/(\d+)/[a-z0-9][a-z0-9-]*$")
DAL_IZINLI = re.compile(
    r"^(main|develop|release/[0-9][\w.]*|hotfix/\d+/[a-z0-9][a-z0-9-]*|feature/\d+/[a-z0-9][a-z0-9-]*)$")


def simdi():
    return datetime.datetime.now().astimezone().strftime("%Y-%m-%d %H:%M")


def git(*a, kok=None):
    try:
        r = subprocess.run(["git", "-C", kok or KOK, *a], capture_output=True, text=True)
        return r.returncode, r.stdout.strip()
    except OSError:
        return 127, ""


def frontmatter(yol):
    """Basit 'anahtar: değer' ön yazısı (yorumlar # ile atılır)."""
    metin = open(yol, encoding="utf-8").read()
    veri, gövde = {}, metin
    if metin.startswith("---"):
        parca = metin.split("---", 2)
        if len(parca) >= 3:
            for satir in parca[1].splitlines():
                if ":" in satir and not satir.lstrip().startswith("#"):
                    k, v = satir.split(":", 1)
                    veri[k.strip()] = v.split("#")[0].strip()
            gövde = parca[2]
    return veri, gövde


def epik_klasoru(kok, epik):
    adaylar = sorted(glob.glob(os.path.join(kok, "plan", "epics", epik + "*")))
    adaylar = [a for a in adaylar if os.path.isdir(a)
               and re.match(re.escape(epik) + r"(?![0-9])", os.path.basename(a))]
    return adaylar[0] if adaylar else None


def epikler(kok):
    sonuc = []
    for d in sorted(glob.glob(os.path.join(kok, "plan", "epics", "E*"))):
        m = re.match(r"(E\d+)", os.path.basename(d))
        if os.path.isdir(d) and m:
            sonuc.append(m.group(1))
    return sonuc


def gorevleri_oku(kok, epik):
    """Dönen: görev listesi; her görev {dosya, ust, kriterler[(id,tur,metin)]}."""
    d = epik_klasoru(kok, epik)
    gorevler = []
    if not d:
        return gorevler
    for yol in sorted(glob.glob(os.path.join(d, "tasks", "*.md"))):
        ust, govde = frontmatter(yol)
        kr = []
        for satir in govde.splitlines():
            m = KRITER_RE.match(satir)
            if m:
                kr.append((m.group(1).upper(), (m.group(2) or "otomatik").lower(), m.group(3)))
        gorevler.append({"dosya": os.path.relpath(yol, kok), "ust": ust, "kriterler": kr})
    return gorevler


def etiket_regex(kid):
    # E01-K1 veya E01_K1; E01-K10 ile karışmasın
    return re.compile(r"(?<![0-9A-Za-z])" + kid.replace("-", "[-_]") + r"(?![0-9])")


def test_dosyalarinda_ara(kok, kidler):
    dizinler = os.environ.get("TEST_DIRS", "tests test src/test __tests__ spec").split()
    bulunan = {k: [] for k in kidler}
    rxler = {k: etiket_regex(k) for k in kidler}
    for dz in dizinler:
        for yol_kok, _, dosyalar in os.walk(os.path.join(kok, dz)):
            if any(p in yol_kok for p in ("node_modules", ".git", "__pycache__")):
                continue
            for f in dosyalar:
                yol = os.path.join(yol_kok, f)
                try:
                    if os.path.getsize(yol) > 1_000_000:
                        continue
                    icerik = open(yol, encoding="utf-8").read()
                except (OSError, UnicodeDecodeError):
                    continue
                for k, rx in rxler.items():
                    if rx.search(icerik):
                        bulunan[k].append(os.path.relpath(yol, kok))
    return bulunan


def junit_oku(desen, kok):
    """Dönen: [(ad, durum)] durum: gecti|kaldi|atlandi"""
    sonuc = []
    for yol in sorted(glob.glob(os.path.join(kok, desen), recursive=True)):
        try:
            kok_el = ET.parse(yol).getroot()
        except ET.ParseError:
            continue
        for tc in kok_el.iter("testcase"):
            ad = (tc.get("classname") or "") + "." + (tc.get("name") or "")
            samanlik = ad + " " + " ".join((e.text or "") for e in tc.iter("system-out"))
            if tc.find("failure") is not None or tc.find("error") is not None:
                d = "kaldi"
            elif tc.find("skipped") is not None:
                d = "atlandi"
            else:
                d = "gecti"
            sonuc.append((ad.strip("."), d, samanlik))
    return sonuc


def kanit_yolu(klasor):
    return os.path.join(klasor, "kanit.json")


def kanit_oku(klasor):
    try:
        return json.load(open(kanit_yolu(klasor), encoding="utf-8"))
    except (OSError, ValueError):
        return None


def kanit_yaz(klasor, veri):
    json.dump(veri, open(kanit_yolu(klasor), "w", encoding="utf-8"), ensure_ascii=False, indent=2)
    open(kanit_yolu(klasor), "a").write("\n")


def tablo_uret(klasor, epik, kok, veri):
    gorevler = {g["dosya"]: g for g in gorevleri_oku(kok, epik)}
    pr_of = {}
    for g in gorevler.values():
        for kid, _, _ in g["kriterler"]:
            pr_of[kid] = (g["ust"].get("id", ""), g["ust"].get("pr", ""))
    sat = ["# Doğrulama: " + epik, "",
           "> Bu dosya `scripts/dogrula.py` ile üretilir (kaynak: kanit.json). **Elle düzenleme.**", "",
           "Etiket: `%s`  Commit: `%s`  Tarih: %s" % (veri.get("etiket", "-"), veri.get("commit", "-"), veri.get("tarih", "-")),
           "", "| Kriter | Alt iş | Tür | Kanıtlayan test | PR | Sonuç | Tarih |", "|---|---|---|---|---|---|---|"]
    for kid, k in sorted(veri.get("kriterler", {}).items()):
        alt, pr = pr_of.get(kid, (k.get("alt_is", ""), ""))
        testler = "<br>".join("`%s`" % t for t in k.get("testler", [])) or ("senin cevabın" if k.get("tur") == "elle" else "-")
        sat.append("| %s %s | %s | %s | %s | %s | %s | %s |" % (
            kid, k.get("metin", "")[:60], alt, k.get("tur", ""), testler, ("#" + pr.lstrip("#")) if pr else "-",
            k.get("sonuc", "BOS"), k.get("tarih", "")))
    sat += ["", "Sonuç değerleri: YESIL, KIRMIZI, BOS. BOS veya KIRMIZI satır varsa epik kapanmaz.", ""]
    open(os.path.join(klasor, "verification.md"), "w", encoding="utf-8").write("\n".join(sat))


# ---------------------------------------------------------------- kanit
def cmd_kanit(a):
    kok = os.path.abspath(a.yaz or KOK)
    klasor = epik_klasoru(kok, a.epik)
    if not klasor:
        print("Epik klasörü yok: plan/epics/%s*" % a.epik, file=sys.stderr)
        return 2
    gorevler = gorevleri_oku(kok, a.epik)
    kriterler = [(kid, tur, metin, g["ust"].get("id", "")) for g in gorevler for kid, tur, metin in g["kriterler"]]
    eski = kanit_oku(klasor) or {}
    eski_k = eski.get("kriterler", {})
    testler_dosyada = test_dosyalarinda_ara(os.path.abspath(a.kaynak or kok), [k[0] for k in kriterler])
    junit = junit_oku(a.junit, os.path.abspath(a.kaynak or kok)) if a.junit else []
    yeni = {}
    for kid, tur, metin, alt in kriterler:
        rx = etiket_regex(kid)
        if tur == "elle":
            o = eski_k.get(kid, {})
            yeni[kid] = {"tur": "elle", "alt_is": alt, "metin": metin, "sonuc": o.get("sonuc", "BOS"),
                         "tarih": o.get("tarih", ""), "not": o.get("not", "")}
            continue
        eslesen = [(ad, d) for ad, d, ham in junit if rx.search(ham)]
        if any(d == "kaldi" for _, d in eslesen):
            sonuc = "KIRMIZI"
        elif eslesen and all(d == "gecti" for _, d in eslesen):
            sonuc = "YESIL"
        else:
            sonuc = "BOS"  # test yok, koşmadı veya atlandı
        yeni[kid] = {"tur": "otomatik", "alt_is": alt, "metin": metin, "sonuc": sonuc, "tarih": simdi(),
                     "testler": [ad for ad, _ in eslesen], "test_dosyasi": testler_dosyada.get(kid, [])}
    veri = {"epik": a.epik, "etiket": a.etiket, "commit": a.commit, "tarih": simdi(), "kriterler": yeni}
    kanit_yaz(klasor, veri)
    tablo_uret(klasor, a.epik, kok, veri)
    ozet = {s: sum(1 for k in yeni.values() if k["sonuc"] == s) for s in ("YESIL", "KIRMIZI", "BOS")}
    print("Kanıt yazıldı: %s  %s" % (os.path.relpath(klasor, kok), ozet))
    return 0


# ---------------------------------------------------------------- sor / onay
def elle_bekleyenler(veri):
    return [(k, v) for k, v in sorted(veri.get("kriterler", {}).items())
            if v.get("tur") == "elle" and v.get("sonuc") != "YESIL"]


def cmd_sor(a, kok=None):
    kok = kok or KOK
    klasor = epik_klasoru(kok, a.epik)
    veri = kanit_oku(klasor) if klasor else None
    if not veri:
        print("Önce tam QA koşmalı (kanit.json yok): scripts/full_qa.sh --freeze %s" % a.epik, file=sys.stderr)
        return 2
    bek = elle_bekleyenler(veri)
    if not bek:
        print("Elle onay bekleyen kriter yok.")
        return 0
    if not sys.stdin.isatty():
        print("Elle onay bekleyen kriterler (kullanıcıya sorulmalı; cevap: dogrula.py onay <KRITER> evet|hayir):")
        for k, v in bek:
            print("  %s: %s" % (k, v.get("metin", "")))
        return 3
    for k, v in bek:
        while True:
            c = input("%s: %s\n  Doğru mu? (evet/hayır/atla): " % (k, v.get("metin", ""))).strip().lower()
            if c in ("evet", "e", "hayir", "hayır", "h", "atla", ""):
                break
        if c in ("atla", ""):
            continue
        v["sonuc"] = "YESIL" if c in ("evet", "e") else "KIRMIZI"
        v["tarih"] = simdi()
    kanit_yaz(klasor, veri)
    tablo_uret(klasor, a.epik, kok, veri)
    return 0


def cmd_onay(a):
    m = re.match(r"(E\d+)-K\d+$", a.kriter.upper())
    if not m:
        print("Kriter kimliği E01-K1 biçiminde olmalı", file=sys.stderr)
        return 2
    epik = m.group(1)
    klasor = epik_klasoru(KOK, epik)
    veri = kanit_oku(klasor) if klasor else None
    if not veri or a.kriter.upper() not in veri.get("kriterler", {}):
        print("Bu kriter için kanit.json kaydı yok; önce tam QA koşmalı.", file=sys.stderr)
        return 2
    k = veri["kriterler"][a.kriter.upper()]
    if k.get("tur") != "elle":
        print("Bu kriter otomatik test ile kanıtlanır; elle onay kabul edilmez.", file=sys.stderr)
        return 2
    k["sonuc"] = "YESIL" if a.cevap.lower() in ("evet", "e") else "KIRMIZI"
    k["tarih"] = simdi()
    if a.not_:
        k["not"] = a.not_
    kanit_yaz(klasor, veri)
    tablo_uret(klasor, epik, KOK, veri)
    print("%s: %s (%s)" % (a.kriter.upper(), k["sonuc"], k["tarih"]))
    return 0


# ---------------------------------------------------------------- denetle
class Bulgular:
    def __init__(self):
        self.liste = []

    def ekle(self, seviye, yer, mesaj):
        self.liste.append((seviye, yer, mesaj))

    def hata_var(self):
        return any(s == "HATA" for s, _, _ in self.liste)


def epik_denetle(kok, epik, b, kapanis=False):
    klasor = epik_klasoru(kok, epik)
    ep_yol = os.path.join(klasor, "epic.md")
    ep_ust = frontmatter(ep_yol)[0] if os.path.exists(ep_yol) else {}
    ep_durum = ep_ust.get("durum", "")
    kapali = kapanis or ep_durum == "completed"
    seviye_eksik = "HATA" if kapali else "UYARI"
    gorevler = gorevleri_oku(kok, epik)
    if not gorevler:
        b.ekle("UYARI", epik, "alt iş dosyası yok")
    tum_k = {}
    for g in gorevler:
        u, yer = g["ust"], g["dosya"]
        durum, issue, dal, pr = u.get("durum", ""), u.get("issue", ""), u.get("dal", ""), u.get("pr", "")
        if not issue:
            b.ekle("UYARI" if durum in ("", "created") else "HATA", yer, "issue numarası yok")
        if dal:
            m = DAL_RE.match(dal)
            if not m:
                b.ekle("HATA", yer, "dal adı kurala uymuyor: %s (feature/<issue-no>/<kisa-aciklama>)" % dal)
            elif issue and m.group(1) != issue.lstrip("#"):
                b.ekle("HATA", yer, "dal adındaki issue no (%s) ile issue alanı (%s) farklı" % (m.group(1), issue))
        elif durum in ("in_progress", "completed"):
            b.ekle("UYARI", yer, "dal alanı boş")
        if durum == "completed" and not pr:
            b.ekle("HATA", yer, "completed ama pr alanı boş")
        if kapanis and durum != "completed":
            b.ekle("HATA", yer, "epik kapanırken alt iş completed değil (durum: %s)" % (durum or "boş"))
        if not g["kriterler"]:
            b.ekle("HATA", yer, "kabul kriteri yok (E01-K1: ... biçiminde yazılmalı)")
        for kid, tur, _ in g["kriterler"]:
            if not kid.startswith(epik + "-"):
                b.ekle("HATA", yer, "%s: kriter kimliği epik öneki %s ile başlamalı" % (kid, epik))
            if kid in tum_k:
                b.ekle("HATA", yer, "%s: kriter kimliği tekrar ediyor (%s)" % (kid, tum_k[kid]))
            tum_k[kid] = (yer, tur)
    veri = kanit_oku(klasor)
    testler = test_dosyalarinda_ara(kok, [k for k, (_, t) in tum_k.items() if t == "otomatik"])
    for kid, (yer, tur) in tum_k.items():
        if tur == "otomatik" and not testler.get(kid):
            b.ekle(seviye_eksik, yer, "%s: etiketli test bulunamadı (test adına/yorumuna %s yaz)" % (kid, kid))
    if kapali or kapanis:
        if not veri:
            b.ekle("HATA", epik, "kanit.json yok: tam QA koşmamış")
            return
    if not veri:
        if tum_k:
            b.ekle("UYARI", epik, "henüz kanıt koşusu yok (tam QA koşunca üretilir)")
        return
    for kid in tum_k:
        k = veri.get("kriterler", {}).get(kid)
        if k is None:
            b.ekle(seviye_eksik, epik, "%s: kanıt kaydı yok (kriter sonradan eklenmiş; tam QA'yı yeniden koş)" % kid)
        elif k.get("sonuc") != "YESIL":
            b.ekle(seviye_eksik, epik, "%s: sonuç %s" % (kid, k.get("sonuc")))
    if kapali:
        et, cm = veri.get("etiket", ""), veri.get("commit", "")
        rc, _ = git("rev-parse", "-q", "--verify", "refs/tags/" + et, kok=kok)
        if rc != 0:
            b.ekle("HATA", epik, "kanıt etiketi %s depoda yok" % et)
        else:
            rc, _ = git("diff", "--quiet", et, "HEAD", "--", ".", ":(exclude)plan", ":(exclude)logs", kok=kok)
            if rc != 0:
                b.ekle("HATA", epik, "%s etiketinden sonra kod değişmiş; tam QA'yı yeniden koş" % et)
        rapor = os.path.join(kok, "logs", "qa", epik + ".md")
        if os.path.exists(rapor):
            r = open(rapor, encoding="utf-8").read()
            if "RESULT: GREEN" not in r:
                b.ekle("HATA", epik, "tam QA raporu yeşil değil (logs/qa/%s.md)" % epik)
            m = re.search(r"commit:\s*(\w+)", r)
            if m and cm and not cm.startswith(m.group(1)) and not m.group(1).startswith(cm):
                b.ekle("HATA", epik, "rapor commit'i (%s) kanıt commit'i (%s) ile aynı değil" % (m.group(1), cm[:7]))
        else:
            b.ekle("UYARI", epik, "tam QA raporu bu bilgisayarda yok (logs/qa/%s.md); yalnızca kanıt dosyasına güveniliyor" % epik)


def genel_denetle(kok, b):
    rc, dal = git("rev-parse", "--abbrev-ref", "HEAD", kok=kok)
    if rc == 0 and dal != "HEAD" and not DAL_IZINLI.match(dal):
        b.ekle("HATA", "git", "dal adı kurala uymuyor: %s" % dal)
    durum = os.path.join(kok, "plan", "DURUM.md")
    if not os.path.exists(durum):
        b.ekle("UYARI", "plan/DURUM.md", "yok (oturum devri yönergesi)")
    else:
        rc, t = git("log", "-1", "--format=%ct", kok=kok)
        if rc == 0 and t.isdigit() and os.path.getmtime(durum) < int(t):
            b.ekle("UYARI", "plan/DURUM.md", "son commit'ten eski; oturum sonunda güncellenmemiş olabilir")
    rc, kirli = git("status", "--porcelain", kok=kok)
    if rc == 0 and kirli:
        b.ekle("UYARI", "git", "commit edilmemiş değişiklik var")


def rapor_yaz(kok, b, baslik):
    sat = ["# Denetim: " + baslik, "tarih: " + simdi(), ""]
    if not b.liste:
        sat.append("Bulgu yok.")
    for s, yer, m in b.liste:
        sat.append("- %s  %s: %s" % (s, yer, m))
    os.makedirs(os.path.join(kok, "logs", "qa"), exist_ok=True)
    open(os.path.join(kok, "logs", "qa", "denetim.md"), "w", encoding="utf-8").write("\n".join(sat) + "\n")
    print("\n".join(sat))


def cmd_denetle(a):
    b = Bulgular()
    genel_denetle(KOK, b)
    for e in ([a.epik] if a.epik else epikler(KOK)):
        if epik_klasoru(KOK, e):
            epik_denetle(KOK, e, b)
    rapor_yaz(KOK, b, a.epik or "tüm plan")
    return 1 if (a.kati and b.hata_var()) else 0


def cmd_kapat(a):
    klasor = epik_klasoru(KOK, a.epik)
    if not klasor:
        print("Epik yok: " + a.epik, file=sys.stderr)
        return 2
    rc = cmd_sor(a)
    if rc == 3:
        print("\nKapatılamadı: elle onaylar bekleniyor.")
        return 3
    if rc != 0:
        return rc
    b = Bulgular()
    epik_denetle(KOK, a.epik, b, kapanis=True)
    rapor_yaz(KOK, b, a.epik + " kapanış")
    if b.hata_var():
        print("\nEPİK KAPANMADI: yukarıdaki HATA satırları giderilmeli.")
        return 1
    ep = os.path.join(klasor, "epic.md")
    if os.path.exists(ep):
        s = open(ep, encoding="utf-8").read()
        s = re.sub(r"(?m)^(durum:\s*)\S+", r"\1completed", s, count=1)
        open(ep, "w", encoding="utf-8").write(s)
    print("\nEPİK KAPANDI (dosya): %s completed. Issue'yu kapatmak için kullanıcı onayı iste." % a.epik)
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="komut", required=True)
    k = s.add_parser("kanit"); k.add_argument("epik"); k.add_argument("--etiket", default="-")
    k.add_argument("--commit", default="-"); k.add_argument("--junit", default=os.environ.get("JUNIT_GLOB", ""))
    k.add_argument("--yaz", help="kanıtın yazılacağı proje kökü (varsayılan: bu kök)")
    k.add_argument("--kaynak", help="test dosyalarının ve JUnit çıktılarının bulunduğu kök (varsayılan: yaz)")
    so = s.add_parser("sor"); so.add_argument("epik")
    o = s.add_parser("onay"); o.add_argument("kriter"); o.add_argument("cevap", choices=["evet", "hayir", "e", "h"])
    o.add_argument("--not", dest="not_")
    d = s.add_parser("denetle"); d.add_argument("--epik"); d.add_argument("--kati", action="store_true")
    c = s.add_parser("kapat"); c.add_argument("epik")
    a = p.parse_args()
    return {"kanit": cmd_kanit, "sor": cmd_sor, "onay": cmd_onay, "denetle": cmd_denetle, "kapat": cmd_kapat}[a.komut](a)


if __name__ == "__main__":
    sys.exit(main())
