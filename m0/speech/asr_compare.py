"""One ASR model on one test set: asr_compare.py MODEL DATA_DIR. DATA_DIR/index.json lists {lang, file, text}.
Conditions: clean, and loud music (speech only 3 dB above it). Error is WER for English, CER for ja/zh/ko."""
import json, os, re, sys, time, unicodedata
os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np, soundfile as sf, pynvml
from scipy.signal import resample_poly
NAME, D = sys.argv[1], sys.argv[2]; HERE = os.path.dirname(os.path.abspath(__file__))
pynvml.nvmlInit(); h = pynvml.nvmlDeviceGetHandleByIndex(0); used = lambda: pynvml.nvmlDeviceGetMemoryInfo(h).used / 2**20
v0 = used(); t0 = time.time()
LANG = dict(en="English", ja="Japanese", zh="Chinese", ko="Korean")
if NAME.startswith("qwen"):
    import torch
    from transformers import AutoProcessor, Qwen3ASRForConditionalGeneration
    r = {"qwen06": "Qwen/Qwen3-ASR-0.6B-hf", "qwen17": "Qwen/Qwen3-ASR-1.7B-hf"}[NAME]
    p = AutoProcessor.from_pretrained(r); m = Qwen3ASRForConditionalGeneration.from_pretrained(r, dtype=torch.float16).to("cuda").eval()
    def run(x, l):
        i = p.apply_transcription_request(audio=x, language=LANG[l]).to("cuda", torch.float16)
        with torch.inference_mode(): o = m.generate(**i, max_new_tokens=200, do_sample=False)
        return p.batch_decode(o[:, i["input_ids"].shape[1]:], skip_special_tokens=True)[0].split("<asr_text>")[-1]
else:
    import torch  # puts the CUDA libraries on the path
    from faster_whisper import WhisperModel
    m = WhisperModel({"turbo": "deepdml/faster-whisper-large-v3-turbo-ct2", "small": "small"}[NAME], device="cuda", compute_type="float16")
    def run(x, l):
        s, _ = m.transcribe(x, language=l, beam_size=1, condition_on_previous_text=False); return "".join(q.text for q in s)
def norm(s, l):
    s = unicodedata.normalize("NFKC", s).lower()
    if l == "en": return re.sub(r"[^a-z0-9' ]", " ", s.replace("%", " percent").replace("-", " ")).split()
    return [c for c in s if unicodedata.category(c)[0] in "LN"]
def edits(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        q, d[0] = d[0], i
        for j, y in enumerate(b, 1): q, d[j] = d[j], min(d[j] + 1, d[j-1] + 1, q + (x != y))
    return d[-1]
def music(n):
    t = np.arange(n) / 16000; y = np.zeros(n); rng = np.random.default_rng(1)
    for a in range(0, n, 8000):
        s = t[a:a+8000] - t[a]
        for f in ((220, 277, 330), (196, 247, 294), (175, 220, 262), (165, 208, 247))[a // 8000 % 4]:
            for k in range(1, 5): y[a:a+8000] += np.sin(2*np.pi*f*k*s) / k * np.exp(-2*s)
        y[a:a+len(s)] += rng.normal(size=len(s)) * np.exp(-40*s) * 2
    return y
rms = lambda v: np.sqrt(np.mean(v**2) + 1e-12)
E, N, T, A = {}, {}, [], 0
items = json.load(open(f"{D}/index.json", encoding="utf-8")); first = True
for it in items:
    x, sr = sf.read(f"{D}/{it['file']}", dtype="float32")
    if x.ndim > 1: x = x.mean(1)
    if sr != 16000: g = np.gcd(sr, 16000); x = resample_poly(x, 16000 // g, sr // g)
    x = (x / rms(x) * .06).astype("float32"); z = music(len(x))
    if first: run(x, it["lang"]); first = False; load = time.time() - t0
    for c, y in (("sạch", x), ("nhạc to", (x + z / rms(z) * .06 * 10**(-3/20)).astype("float32"))):
        t = time.perf_counter(); o = run(y, it["lang"]); T.append((time.perf_counter() - t) * 1000); A += len(x) / 16000
        r = norm(it["text"], it["lang"]); k = (it["lang"], c); E[k] = E.get(k, 0) + edits(r, norm(o, it["lang"])); N[k] = N.get(k, 0) + len(r)
res = dict(model=NAME, error={f"{a} {b}": round(100 * E[a, b] / N[a, b], 1) for a, b in E}, ms_median=round(float(np.median(T))), ms_p95=round(float(np.percentile(T, 95))),
           rtf=round(sum(T) / 1000 / A, 3), vram_mb=round(used() - v0), load_s=round(load, 1), clips=len(items))
os.makedirs(f"{HERE}/../out/asr", exist_ok=True); json.dump(res, open(f"{HERE}/../out/asr/compare_{os.path.basename(D.rstrip('/'))}_{NAME}.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(json.dumps(res, ensure_ascii=False))
