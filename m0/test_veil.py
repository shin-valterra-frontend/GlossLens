"""Takes the subtitle card at several slider values over made-up desktops and measures how well its text reads.
Text colour against the pixels right around the letters; the worst 5 % of those pixels counts.   test_veil.py OUT_DIR"""
import os, subprocess, sys
import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation as grow
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[1]); P = f"{R}/data/user_prefs.toml"; os.makedirs(O, exist_ok=True)
def run(steps, page, secs, tag):
    e = dict(os.environ, KD_PANEL="1", KD_EXIT=str(secs), KD_OUT="CABLE Input", KD_SNAP=f"{O}/{tag}-", KD_STEPS=steps, KD_PAGE=page); subprocess.run([f"{R}/target/release/glosslens.exe"], env=e, timeout=secs + 25)
    return [tuple(l.split("tone ")[1].split()) for l in open(f"{R}/data/app.log", encoding="utf-8") if "step " in l]
lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
BOX = dict(card=(300, 566, 380, 76), panel=(208, 34, 300, 24), tile=(384, 396, 110, 16))
def lum(f, box):
    im = Image.open(f).convert("RGB"); s = im.width / 1466; x, y, w, h = [round(v * s) for v in BOX[box]]
    return (lin(np.asarray(im).astype(float)[y:y+h, x:x+w] / 255) * [.2126, .7152, .0722]).sum(2), s
def score(f, box, solid, light):
    ref, s = lum(solid, box); t = ref < ref.min() + .25 * (ref.max() - ref.min()) if light else ref > .75 * ref.max()      # letters, taken from the solid card
    L, _ = lum(f, box); near = grow(t, iterations=round(2 * s)) & ~grow(t, iterations=1); a = np.median(L[t])
    b = np.percentile(L[near], 5 if light else 95); return (b + .05) / (a + .05) if light else (a + .05) / (b + .05)
keep = open(P, encoding="utf-8").read() if os.path.exists(P) else None; ok = True
try:
    # Walks up to +100 and back down, so the zone around 0 is seen in both colour pairs.
    V = [-100, -50, 0, 14, 15, 50, 100, 14, 0, -14, -15]; want = ["dark"] * 4 + ["light"] * 6 + ["dark"]
    for page in ("white", "black", "mixed"):
        got = run(",".join(map(str, V)) + ",reset", page, 12, page); ok &= got == [(str(v), w) for v, w in zip(V, want)] + [("0", "dark")]
        for v, w in dict.fromkeys(zip(V, want)):
            f = f"{O}/{page}-{v}-{w}.png"; c = [score(f, "card", f"{O}/{page}-{100 if w == 'light' else -100}-{w}.png", w == "light"), *(score(f, b, f"{O}/{page}--100-dark.png", False) for b in ("panel", "tile"))]; ok &= min(c) >= 4.5
            print(f"{page:6}{v:>5} {w:5} subtitle {c[0]:4.1f}:1   panel {c[1]:4.1f}:1   tile {c[2]:4.1f}:1{'' if min(c) >= 4.5 else '   LOW'}")
        print("  reset ->", got[-1])
    run("35,7", "white", 5, "set"); a = open(P, encoding="utf-8").read(); b = run("keep", "white", 5, "again"); print("7 light saved:", "tone = 7" in a and "light = true" in a, "- after reopening:", b); ok &= b == [("7", "light")]
finally:
    if keep is not None: open(P, "w", encoding="utf-8").write(keep)
print("PASS" if ok else "FAIL"); sys.exit(not ok)
