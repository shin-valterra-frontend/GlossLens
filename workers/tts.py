"""Voice worker: JSON lines on stdin, binary audio on stdout.

stdin   {"id": 7, "text": "...", "voice": "Adam"}   speak
        {"cancel": true}                            drop everything queued and the sentence in progress
stdout  frames of  <u32 id> <i32 n> then n float32 samples, 48 kHz mono
        n = 0: sentence finished,  n = -1: worker ready,  n = -2: sentence failed
"""
import json, os, queue, struct, sys, threading
os.environ.setdefault("HF_HUB_OFFLINE", "1")
real = os.fdopen(os.dup(1), "wb"); os.dup2(2, 1)   # libraries that print must not corrupt the audio stream
import numpy as np
from vieneu.v3turbo import V3TurboVieNeuTTS
q, epoch = queue.Queue(), 0
def send(i, n, a=b""): real.write(struct.pack("<Ii", i, n) + a); real.flush()
def reader():
    global epoch
    for l in sys.stdin.buffer:
        try: m = json.loads(l)
        except ValueError: continue
        if m.get("cancel"): epoch += 1
        else: q.put((epoch, m))
    q.put(None)
eng = {}
def engine(p):
    if p not in eng: eng[p] = V3TurboVieNeuTTS(backend="onnx", device="cpu", precision=p)
    return eng[p]
for _ in engine("int8").infer_stream("Xin chào.", voice="Adam", apply_watermark=False): pass
threading.Thread(target=reader, daemon=True).start(); send(0, -1)
while (j := q.get()) is not None:
    ep, m = j
    if ep != epoch: continue
    try:
        for a in engine(m.get("precision", "int8")).infer_stream(m["text"], voice=m["voice"], apply_watermark=False):
            if ep != epoch: break
            a = np.asarray(a, "<f4").reshape(-1)
            if len(a): send(m["id"], len(a), a.tobytes())
        send(m["id"], 0)
    except Exception as e: print("tts:", e, file=sys.stderr); send(m["id"], -2)
os._exit(0)
