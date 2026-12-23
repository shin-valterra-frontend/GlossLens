"""Every VieNeu v3 Turbo preset: pitch, pace, how well Whisper understands it, and how far the voices are from each other.
  voice_survey.py say OUT PART PARTS    writes the samples (run the parts side by side)
  voice_survey.py score OUT             reads them back and prints the table"""
import json, os, re, sys
os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np, soundfile as sf
T = ["Ngân hàng trung ương đã tăng lãi suất thêm một phần tư điểm vào chiều thứ Tư.",
     "Thật lòng mà nói, lúc đầu tôi không tin cô ấy, nhưng khi cô ấy cho tôi xem bức thư, tôi mới hiểu.",
     "Bạn có thể đổi ngôn ngữ mà không cần khởi động lại trò chơi."]
OUT = sys.argv[2]; os.makedirs(OUT, exist_ok=True)
import vieneu
V = json.load(open(os.path.join(os.path.dirname(vieneu.__file__), "assets", "voices_v3_turbo.json"), encoding="utf-8"))["presets"]
name = lambda v, i: os.path.join(OUT, f"{v}_{i}.wav".replace(" ", "_"))
def pitch(x, sr=48000):
    x = x[::3]; sr //= 3; n = 640; f = []
    for k in range(0, len(x) - n, 320):
        w = x[k:k+n] - x[k:k+n].mean(); e = (w * w).sum()
        if e < 0.6: continue
        a = np.fft.irfft(np.abs(np.fft.rfft(w, 2 * n)) ** 2)[:n]; lo, hi = sr // 400, sr // 65; j = lo + int(np.argmax(a[lo:hi]))
        if a[j] > 0.5 * a[0]: f.append(sr / j)
    return np.median(f), np.percentile(f, 90) / np.percentile(f, 10)
if sys.argv[1] == "say":
    from vieneu.v3turbo import V3TurboVieNeuTTS as C
    m = C(backend="onnx", device="cpu", precision="int8")
    for v in sorted(V)[int(sys.argv[3])::int(sys.argv[4])]:
        for i, t in enumerate(T): sf.write(name(v, i), np.concatenate([np.asarray(a, "f4").reshape(-1) for a in m.infer_stream(t, voice=v, apply_watermark=False)]), 48000)
else:
    import torch  # noqa: F401
    from faster_whisper import WhisperModel
    from scipy.signal import resample_poly
    m = WhisperModel("deepdml/faster-whisper-large-v3-turbo-ct2", device="cuda", compute_type="int8_float16")
    norm = lambda s: re.sub(r"[^\w\s]", "", s.lower()).split(); emb = {v: np.array(V[v]["speaker_emb"]) for v in V}; emb = {k: e / np.linalg.norm(e) for k, e in emb.items()}
    def dist(a, b):
        d = np.arange(len(b) + 1)
        for x in a: p = d.copy(); d[0] += 1; [d.__setitem__(j, min(p[j] + 1, d[j-1] + 1, p[j-1] + (x != b[j-1]))) for j in range(1, len(b) + 1)]
        return d[-1]
    for v in sorted(V, key=lambda v: (V[v]["gender"], V[v]["description"])):
        xs = [sf.read(name(v, i), dtype="float32")[0] for i in range(len(T))]; err = 0
        for x, t in zip(xs, T): s, _ = m.transcribe(resample_poly(x, 1, 3), language="vi", beam_size=5); err += dist(norm(t), norm("".join(q.text for q in s)))
        f, sp = pitch(np.concatenate(xs)); near = sorted(((float(emb[v] @ emb[o]), o) for o in V if o != v and V[o]["gender"] == V[v]["gender"]), reverse=True)[:2]
        print(f"{v:16} {V[v]['description']:36} {f:4.0f}Hz range {sp:.2f}  {sum(len(norm(t)) for t in T) / sum(map(len, xs)) * 48000 * 60:4.0f} w/min  err {err}/{sum(len(norm(t)) for t in T)}  near {near[0][1]} {near[0][0]:.2f}", flush=True)
