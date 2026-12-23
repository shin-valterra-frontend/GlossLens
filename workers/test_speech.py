"""Feeds WAV files to the speech worker at real speed and reports how far the Vietnamese runs behind. KD_WORKER names another worker file to compare with.
A .txt beside the WAV (see m0/speech/make_talk.py) says who speaks when; then the speakers are checked too."""
import json, subprocess, sys, threading, time, os
import numpy as np, soundfile as sf
from scipy.signal import resample_poly
P = subprocess.Popen([sys.executable, "-X", "utf8", os.environ.get("KD_WORKER") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "speech.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
while json.loads(l := P.stdout.readline())["t"] != "ready": print(l.decode())
xs, cast, n = [np.zeros(8000, "f4")], [], 8000
for f in sys.argv[1:]:
    x, sr = sf.read(f, dtype="float32"); g = np.gcd(sr, 16000); x = resample_poly(x, 16000 // g, sr // g).astype("f4") * 0.8; t = os.path.splitext(f)[0] + ".txt"
    if os.path.isfile(t): cast += [(n + float(a) * 16000, n + float(b) * 16000, c) for a, b, c, _ in (r.split("\t") for r in open(t, encoding="utf-8").read().splitlines())]
    xs += [x, np.zeros(int(float(os.environ.get("GAP", 0.6)) * 16000), "f4")]; n += len(xs[-2]) + len(xs[-1])
x = np.concatenate(xs + [np.zeros(24000, "f4")]); t0 = time.time(); d1, d2, lag, size, seen, prev = [], [], [], [], {}, 8000
def feed():
    for i in range(0, len(x) - 512, 512):
        w = t0 + i / 16000 - time.time()
        if w > 0: time.sleep(w)
        P.stdin.write(x[i:i+512].tobytes()); P.stdin.flush()
    P.stdin.close()
threading.Thread(target=feed, daemon=True).start(); right = 0; pairs = []
for l in P.stdout:
    e = json.loads(l); at = time.time() - t0; end = e.get("end", 0) / 16000
    if e["t"] == "partial": continue
    if e["t"] == "final": d1.append((at - end) * 1000); print(f"      {e['text']}", flush=True); continue
    who = ""
    if e["t"] == "vi":
        d2.append((at - end) * 1000); lag.append(at - (prev / 16000 + end) / 2); size.append(e["end"] - prev)
        if cast: who = max(cast, key=lambda c: min(c[1], e["end"]) - max(c[0], prev))[2]; pairs.append((who, e.get("spk"), e.get("gender")))
        prev = e["end"]
    print(f"{d2[-1] if d2 else 0:5.0f}ms {who:6} {e.get('spk', '')} {e.get('gender') or ''} | {e['text']}", flush=True)
print(f"clauses {len(d2)}; end of clause to text median {np.median(d1):.0f}, to Vietnamese median {np.median(d2):.0f} max {max(d2):.0f} ms; any word waits {np.average(lag, weights=size):.1f} s on average for its translation")
if cast and pairs[0][1] is not None:
    for p, _, g in pairs: seen.setdefault(p, []).append(_)
    main = {p: max(set(v), key=v.count) for p, v in seen.items()}; ok = sum(main[p] == s for p, s, _ in pairs); print(f"speakers {main}: {ok}/{len(pairs)} clauses with the right person, {'all different' if len(set(main.values())) == len(main) else 'MIXED UP'}")
