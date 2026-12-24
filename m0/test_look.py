"""Pictures of the reading glass without showing anything on the screen: the window stands far outside it and reads a drawn desktop.   test_look.py PAGE_PICTURE OUT_DIR [reading|listening|languages|aloud]"""
import json, os, subprocess, sys, time
from PIL import Image
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[2]); os.makedirs(O, exist_ok=True); P = f"{R}/data/user_prefs.toml"; L = f"{R}/data/app.log"; W, H = 1466, 1330
page = Image.new("RGB", (W, H), "#cfd6dd"); page.paste(Image.open(sys.argv[1]).convert("RGB"), (30, 540)); r, g, b = page.split(); bgra = f"{O}/page.bgra"; open(bgra, "wb").write(Image.merge("RGBA", (b, g, r, Image.new("L", (W, H), 255))).tobytes())
langs = "languages" in sys.argv; reading = "listening" not in sys.argv; wait = [dict(near=1)] * 24 if reading else [dict(near=1)] * 4; shots = []
if "aloud" in sys.argv: shots += [dict(name="aloud", aloud=True)] + [dict(near=1)] * 60
elif langs:
    wait = wait[:12]; shots += [dict(name=f"{l}_{n}", lang=l, tone=int(os.environ.get("KD_TONE", "0")), emphasis=0, style=int(os.environ.get("KD_STYLE", "0")), loud=int(os.environ.get("KD_LOUD", "100")), keep=int(os.environ.get("KD_KEEP", "25")), **x) for l in "vi en zh hi es ar fr pt ru ja ko".split() for n, x in (("page", dict(panel=False)), ("voices", dict(panel=True, tab=0)), ("languages", dict(panel=True, tab=3)))]
elif reading:
    shots += [dict(name=f"e{i}_{t}", tone=t, emphasis=i, ideas=True) for i in range(9) for t in (0, -100)] + [dict(name=f"e0_{t}", tone=t, emphasis=0) for t in (-30, -60, 30, 100)] + [dict(name="e8_100", tone=100, emphasis=8), dict(name="both", tone=0, emphasis=0, view=1), dict(name="original", view=2), dict(name="bare", view=0, tone=0, bare=True), dict(name="bare_dark", tone=-100)]
else:
    T = ["ông Tim Cook đã bán 159 tàu cho Nhật Bản,\nnhiều tàu tốt được đóng với chi phí rất lớn.", "nhưng tôi không muốn đi nữa", "Năm ngoái họ quyết định xây nhà máy\ncho 2.000 người ở Nevada."]
    shots += [dict(name=f"s{k}_{t}", tone=t, on=True, w=900, h=102, text=x) for k, x in enumerate(T) for t in (0, -100, 100, -40, 40)] + [dict(name=f"m{i}_{t}", tone=t, on=True, strip=True, emphasis=i, text=T[2], idea="quyết định xây nhà máy") for i in range(7) for t in (0, 100)] + [dict(strip=False), dict(name="bare", tone=0, bare=True), dict(name="bare_light", tone=100)]
steps = [json.dumps(x, ensure_ascii=False) for x in wait] + [json.dumps(x, ensure_ascii=False) for q in shots for x in ((dict({k: v for k, v in q.items() if k != "name"}), q) if "name" in q else (q,))]
open(f"{O}/steps.txt", "w", encoding="utf-8").write("\n".join(steps)); keep = open(P, encoding="utf-8").read() if os.path.exists(P) else ""
open(P, "w", encoding="utf-8").write('voice = "Adam"\nlens = [760.0, 620.0]\n'); open(f"{O}/mouse.txt", "w").write(os.environ.get("AT", "-8700 905") + " 0")
env = dict(os.environ, KD_UI_ONLY="1", KD_AWAY="1", KD_PAGE=bgra, KD_SNAP=f"{O}/", KD_STEPS=f"@{O}/steps.txt", KD_MOUSE=f"{O}/mouse.txt", KD_EXIT=str(int(4 + len(steps) * 0.3))); env.update({"KD_READ": "1"} if reading else {})
if "aloud" in sys.argv: env.pop("KD_UI_ONLY"); env.update(KD_OUT="CABLE Input", KD_DUCK_PID=str(os.getpid()))        # a voice nobody hears, and other sound left alone
try: subprocess.run([f"{R}/target/release/glosslens.exe"], env=env, timeout=70)
finally: open(P, "w", encoding="utf-8").write(keep); os.remove(bgra)
print(open(L, encoding="utf-8").read()[-3500:])
