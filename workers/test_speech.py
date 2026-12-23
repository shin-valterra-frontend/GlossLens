"""Feeds WAV files to the speech worker at real speed and reports the delay from end of speech to text and translation."""
import json, subprocess, sys, threading, time, os
import numpy as np, soundfile as sf
from scipy.signal import resample_poly
P = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(os.path.dirname(os.path.abspath(__file__)), "speech.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding=None)
assert json.loads(P.stdout.readline())["t"] == "ready"
xs = [np.zeros(8000, "f4")]
for f in sys.argv[1:]:
    x, sr = sf.read(f, dtype="float32"); g = np.gcd(sr, 16000); xs += [resample_poly(x, 16000 // g, sr // g).astype("f4") * 0.8, np.zeros(int(float(os.environ.get("GAP", 0.6)) * 16000), "f4")]
x = np.concatenate(xs + [np.zeros(16000, "f4")]); t0 = time.time(); d1, d2 = [], []
def feed():
    for i in range(0, len(x) - 512, 512):
        w = t0 + i / 16000 - time.time()
        if w > 0: time.sleep(w)
        P.stdin.write(x[i:i+512].tobytes()); P.stdin.flush()
    P.stdin.close()
threading.Thread(target=feed, daemon=True).start(); np_ = 0
for l in P.stdout:
    e = json.loads(l); late = (time.time() - t0 - e.get("end", 0) / 16000) * 1000
    if e["t"] == "partial": np_ += 1; continue
    if e["t"] == "final": d1.append(late)
    if e["t"] == "vi": d2.append(late)
    print(e["t"], f"{late:.0f}ms" if "end" in e else "", e.get("lang", ""), " // ".join(e["cues"]).replace("\n", " / ") if e.get("cues") else e["text"], flush=True)
print(f"partials {np_}; end of speech to text median {np.median(d1):.0f} max {max(d1):.0f} ms; to Vietnamese median {np.median(d2):.0f} max {max(d2):.0f} ms")
