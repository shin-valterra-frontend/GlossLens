"""ASR error rate per audio type and gain path. Synthetic proxies, not real films."""
import glob, os, re, sys, time, json
os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np, soundfile as sf, torch, pynvml
from scipy.signal import lfilter, resample_poly, butter, sosfilt
from faster_whisper import WhisperModel
D, MODEL = sys.argv[1], sys.argv[2]
rng = np.random.default_rng(0)
ref = [l.strip() for l in open(os.path.join(os.path.dirname(__file__), "sentences_en.txt"), encoding="utf-8")]
rms = lambda x: np.sqrt(np.mean(x**2) + 1e-20)
def load(i, v):
    x, sr = sf.read(f"{D}/{i:02d}_{v}.wav", dtype="float32"); assert sr == 48000
    return x / rms(x) * 0.07
def music(n):
    t = np.arange(n) / 48000; y = np.zeros(n)
    for k, ch in enumerate([(220, 277, 330), (196, 247, 294), (175, 220, 262), (165, 208, 247)] * 8):
        a = k * 24000
        if a >= n: break
        s = t[a:a+24000] - t[a]
        for f in ch:
            for h in (1, 2, 3, 4): y[a:a+24000] += np.sin(2*np.pi*f*h*s) / h * np.exp(-2*s)
        y[a:a+4800] += rng.normal(size=len(y[a:a+4800])) * np.exp(-60*s[:len(y[a:a+4800])]) * 2
    return (y / rms(y)).astype("float32")
def whisper(x):  # LPC envelope re-excited with noise
    F, H, P = 1440, 720, 48; w = np.hanning(F); y = np.zeros(len(x) + F)
    for a in range(0, len(x) - F, H):
        s = x[a:a+F] * w; r = np.correlate(s, s, "full")[F-1:F+P]
        if r[0] < 1e-6: continue
        R = r[np.abs(np.subtract.outer(np.arange(P), np.arange(P)))] + np.eye(P) * r[0] * 1e-3
        c = np.linalg.solve(R, r[1:]); e = lfilter([1], np.r_[1, -c], rng.normal(size=F))
        y[a:a+F] += e / rms(e) * rms(s) * w
    y = sosfilt(butter(2, 300, "high", fs=48000, output="sos"), y[:len(x)])
    return (y / rms(y) * 0.01).astype("float32")
def item(kind, i):
    x = load(i, "David" if i % 2 else "Zira")
    if kind == "sạch": return x
    if kind == "nhạc nền": return x + music(len(x)) * 0.07 * 10**(-5/20)
    if kind == "chồng tiếng":
        o = load((i+3) % len(ref), "Zira" if i % 2 else "David"); o = np.resize(o, len(x)); return x + o * 10**(-6/20)
    return whisper(x)
def norm(s):
    s = s.lower().replace("%", " percent"); s = re.sub(r"\b20\b", "twenty", s); s = re.sub(r"\b12\b", "twelve", s)
    return re.sub(r"[^a-z' ]", " ", s).split()
def edits(a, b):
    d = list(range(len(b) + 1))
    for i, p in enumerate(a, 1):
        q, d[0] = d[0], i
        for j, r in enumerate(b, 1): q, d[j] = d[j], min(d[j] + 1, d[j-1] + 1, q + (p != r))
    return d[-1]
pynvml.nvmlInit(); h = pynvml.nvmlDeviceGetHandleByIndex(0)
used = lambda: pynvml.nvmlDeviceGetMemoryInfo(h).used / 2**20
v0 = used(); m = WhisperModel(MODEL, device="cuda", compute_type="float16"); v1 = used()
def run(x):
    y = resample_poly(x, 1, 3).astype("float32"); t = time.perf_counter()
    seg, _ = m.transcribe(y, language="en", beam_size=1, condition_on_previous_text=False, vad_filter=False)
    s = " ".join(q.text for q in seg); return s, (time.perf_counter() - t) * 1000
run(load(0, "David"))
q = lambda x: x  # float path
paths = {"gốc": lambda x: x, "-18 dB không bù": lambda x: x * 10**(-18/20),
         "-18 dB + bù": lambda x: (x * np.float32(10**(-18/20))) * np.float32(10**(18/20)),
         "-60 dB + bù": lambda x: (x * np.float32(1e-3)) * np.float32(1e3)}
res, lat = {}, []
for kind in ["sạch", "nhạc nền", "chồng tiếng", "thì thầm"]:
    xs = [item(kind, i) for i in range(len(ref))]; row = {}
    for p, f in paths.items():
        e = n = 0
        for i, x in enumerate(xs):
            s, ms = run(f(x)); lat.append(ms); e += edits(norm(ref[i]), norm(s)); n += len(norm(ref[i]))
        row[p] = round(100 * e / n, 1)
    res[kind] = row; print(kind, row, flush=True)
out = dict(model=MODEL, wer=res, asr_ms_median=round(float(np.median(lat))), asr_ms_p95=round(float(np.percentile(lat, 95))),
           vram_load_mb=round(v1 - v0), vram_peak_mb=round(used() - v0))
print(out); json.dump(out, open(f"{os.path.dirname(__file__)}/../out/asr/{MODEL}.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
