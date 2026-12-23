"""Vietnamese TTS: time to first audio, real-time factor, VRAM, and sample files."""
import os, sys, time, json, logging
os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np, soundfile as sf, pynvml
NAME, OUT = sys.argv[1], sys.argv[2]
T = ["Xin chào, hôm nay trời đẹp quá.",
     "Ngân hàng trung ương đã tăng lãi suất thêm một phần tư điểm vào chiều thứ Tư.",
     "Nếu bạn mở menu cài đặt, bạn có thể đổi ngôn ngữ mà không cần khởi động lại trò chơi, và doanh thu quý này tăng 12% so với năm 2025."]
pynvml.nvmlInit(); h = pynvml.nvmlDeviceGetHandleByIndex(0)
used = lambda: pynvml.nvmlDeviceGetMemoryInfo(h).used / 2**20
v0 = used(); t = time.perf_counter()
if NAME == "zerotts":
    from zerotts import ZeroTTS
    m = ZeroTTS.from_pretrained(); sr = getattr(m, "sample_rate", 48000)
    voices = [v if isinstance(v, str) else getattr(v, "name", str(v)) for v in m.list_voices()]
    gen = lambda s, v: m.synthesize_stream(s, voice=v)
elif NAME == "vieneu-nano":
    from vieneu.v3nano import V3NanoVieNeuTTS as C
    m = C(); sr = m.sample_rate
    voices = [v[1] if isinstance(v, tuple) else v for v in m.list_preset_voices()]
    gen = lambda s, v: m.infer_stream(s, voice=v, apply_watermark=False)
else:
    from vieneu.v3turbo import V3TurboVieNeuTTS as C
    m = C(backend="onnx", device="cpu", precision="int8" if NAME.endswith("int8") else "fp32"); sr = 48000
    voices = [v[1] if isinstance(v, tuple) else v for v in m.list_preset_voices()]
    gen = lambda s, v: m.infer_stream(s, voice=v, apply_watermark=False)
print("load s", round(time.perf_counter() - t, 1), "voices", voices[:14], flush=True)
def run(s, v):
    t = time.perf_counter(); first = None; a = []
    for c in gen(s, v):
        c = c[0] if isinstance(c, tuple) else c
        c = np.asarray(c, dtype="float32").reshape(-1)
        if first is None and len(c): first = (time.perf_counter() - t) * 1000
        a.append(c)
    a = np.concatenate(a); el = time.perf_counter() - t
    return a, first, el / (len(a) / sr)
run(T[0], voices[0]); rows = []
for i, s in enumerate(T):
    r = [run(s, voices[0]) for _ in range(3)]
    rows.append(dict(words=len(s.split()), first_ms=round(float(np.median([x[1] for x in r]))), rtf=round(float(np.median([x[2] for x in r])), 2)))
    print(rows[-1], flush=True)
for v in voices[:int(sys.argv[3]) if len(sys.argv) > 3 else 3]:
    a, _, _ = run(T[1], v); sf.write(f"{OUT}/{NAME}_{v}.wav".replace(" ", "_"), a, sr)
out = dict(name=NAME, rows=rows, vram_mb=round(used() - v0), sr=sr, voices=len(voices)); print(out)
json.dump(out, open(f"{OUT}/{NAME}.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
