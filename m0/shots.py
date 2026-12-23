"""Opens the app with the gallery and saves pictures of it. shots.py OUT look,font,scale ..."""
import os, subprocess, sys, time
from PIL import ImageGrab, Image
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = sys.argv[1]; P = f"{R}/data/user_prefs.toml"; os.makedirs(O, exist_ok=True)
old = open(P, encoding="utf-8").read() if os.path.exists(P) else None
try:
    for i, a in enumerate(sys.argv[2:]):
        l, f, k = a.split(","); open(P, "w", encoding="utf-8").write(f'look = "{l}"\nfont = "{f}"\nscale = {k}\ncard = [{int(960-450*float(k))}, 640]\n')
        p = subprocess.Popen([f"{R}/target/release/glosslens.exe"], env=dict(os.environ, KD_PANEL="1", KD_EXIT="4", KD_OUT="CABLE Input")); time.sleep(2.2)
        ImageGrab.grab(bbox=(200, 200, 1720, 860)).save(f"{O}/{i}.png"); p.wait(20)
finally:
    if old is None: os.path.exists(P) and os.remove(P)
    else: open(P, "w", encoding="utf-8").write(old)
