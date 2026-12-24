"""Voice cloning worker: the owner's own voice, English only, on this computer.

It runs with the isolated environment data/clone-env (not the app's Python): MeloTTS en-v3 reads the sentence,
OpenVoice V2 changes its voice to the owner's sample. Started only when the "Giọng của tôi" switch is on.

stdin   {"id": 7, "text": "..."}            speak one sentence
        {"enroll": "shin", "wav": "..."}     make data/voices/clone/shin.pth from a sample, once
stdout  frames of <u32 id> <i32 n> then n float32 samples, 48 kHz mono
        n = 0: sentence finished,  n = -1: worker ready,  n = -2: sentence failed
"""
import json, os, struct, sys, time
real = os.fdopen(os.dup(1), "wb"); os.dup2(2, 1)   # libraries print; the audio stream must stay clean
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ENV = os.path.join(ROOT, "data", "clone-env")
CLONE = os.path.join(ROOT, "data", "voices", "clone")
os.environ["HF_HOME"] = os.path.join(ENV, "hf-cache")
sys.path.insert(0, os.path.join(ENV, "src", "MeloTTS-main"))
sys.path.insert(0, os.path.join(ENV, "src", "OpenVoice-main"))
import numpy as np, soundfile as sf, torch, psutil
from openvoice.api import ToneColorConverter
from melo.api import TTS
M = os.path.join(ENV, "models")
OUT = 48000
proc = psutil.Process()
def send(i, n, a=b""): real.write(struct.pack("<Ii", i, n) + a); real.flush()
def log(*a): print("cloning:", *a, file=sys.stderr, flush=True)
def to_48k(a, sr):
    a = np.asarray(a, "<f4").reshape(-1)
    if sr == OUT or not len(a): return a.astype("<f4")
    t = np.arange(int(len(a) * OUT / sr)) * sr / OUT
    return np.interp(t, np.arange(len(a)), a).astype("<f4")
cc = tts = None
def load():
    global cc, tts
    if tts is None:
        t = time.time(); tts = TTS(language="EN", device="cpu", config_path=os.path.join(M, "melo-en-v3", "config.json"), ckpt_path=os.path.join(M, "melo-en-v3", "checkpoint.pth")); log(f"melo loaded {time.time()-t:.2f}s")
    if cc is None:
        t = time.time(); cc = ToneColorConverter(os.path.join(M, "openvoice-v2", "converter", "config.json"), device="cpu")
        cc.load_ckpt(os.path.join(M, "openvoice-v2", "converter", "checkpoint.pth")); log(f"converter loaded {time.time()-t:.2f}s")
def target_se():
    pth = os.path.join(CLONE, "shin.pth")
    if not os.path.isfile(pth): raise FileNotFoundError("no enrolled voice: data/voices/clone/shin.pth")
    return torch.load(pth, map_location="cpu")
send(0, -1)
for line in sys.stdin.buffer:
    try: m = json.loads(line)
    except ValueError: continue
    if "enroll" in m:
        try:
            load(); os.makedirs(CLONE, exist_ok=True)
            se = cc.extract_se([m["wav"]]); torch.save(se, os.path.join(CLONE, m["enroll"] + ".pth")); log("enrolled", m["enroll"])
        except Exception as e: log("enroll failed:", e)
        continue
    i = m["id"]
    try:
        load(); tgt = target_se()
        raw = os.path.join(ENV, "test", "cloning_tmp_raw.wav"); out = os.path.join(ENV, "test", "cloning_tmp_out.wav")
        os.makedirs(os.path.dirname(raw), exist_ok=True)
        t = time.time(); tts.tts_to_file(m["text"], 0, raw, speed=1.0); t_tts = time.time() - t
        t = time.time(); src = cc.extract_se([raw]); cc.convert(raw, src, tgt, output_path=out); t_conv = time.time() - t
        x, sr = sf.read(out, dtype="float32")
        a = to_48k(x, sr)
        log(f"sentence {i}: tts {t_tts:.2f}s convert {t_conv:.2f}s audio {len(a)/OUT:.2f}s rss {proc.memory_info().rss/1e6:.0f}MB")
        if len(a): send(i, len(a), a.tobytes())
        send(i, 0)
    except Exception as e:
        log("sentence failed:", e); send(i, -2)
os._exit(0)
