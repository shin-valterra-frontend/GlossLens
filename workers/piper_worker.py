"""Piper voice worker, a separate process: it holds the GPL-3.0 code (piper-tts and espeak-ng), so the Rust app does not link it.

stdin   {"id": 7, "text": "...", "voice": "en_US-amy-medium"}   speak with the voice of data/voices/<lang>/<voice>.onnx
stdout  frames of  <u32 id> <i32 n> then n float32 samples, 48 kHz mono
        n = 0: sentence finished,  n = -1: worker ready,  n = -2: sentence failed

Only voices that exist under data/voices are loaded; a name is never taken as a path. The voice list and licences are in voice_registry.json.
"""
import glob, json, os, struct, sys
real = os.fdopen(os.dup(1), "wb"); os.dup2(2, 1)   # the library prints; the audio stream must stay clean
import numpy as np
from piper_tts import PiperVoice
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
VOICES = os.path.join(ROOT, "data", "voices")
OUT = 48000
loaded = {}
def send(i, n, a=b""): real.write(struct.pack("<Ii", i, n) + a); real.flush()
def voice(name):
    if name not in loaded:
        hits = glob.glob(os.path.join(VOICES, "*", name + ".onnx"))
        if len(hits) != 1: raise ValueError(f"no voice file for {name}")
        loaded[name] = PiperVoice.load(hits[0], config_path=hits[0] + ".json")
    return loaded[name]
def to_48k(a, sr):
    a = np.asarray(a, "<f4").reshape(-1)
    if sr == OUT or not len(a): return a.astype("<f4")
    t = np.arange(int(len(a) * OUT / sr)) * sr / OUT
    return np.interp(t, np.arange(len(a)), a).astype("<f4")
send(0, -1)
for line in sys.stdin.buffer:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if "probe" in m:   # the owner's computer: which voices really speak; written to data/piper_probe.json, nothing is spoken
        res = {}
        for name in m["probe"]:
            try:
                list(voice(name).synthesize("test")); res[name] = "ok"
            except Exception as e:
                res[name] = f"error: {e}"
        with open(os.path.join(ROOT, "data", "piper_probe.json"), "w", encoding="utf-8") as f: json.dump(res, f, ensure_ascii=False)
        continue
    try:
        v = voice(m["voice"])
        for chunk in v.synthesize(m["text"]):
            a = to_48k(chunk.audio_float_array, chunk.sample_rate)
            if len(a): send(m["id"], len(a), a.tobytes())
        send(m["id"], 0)
    except Exception as e:
        print("piper:", e, file=sys.stderr); send(m["id"], -2)
os._exit(0)
