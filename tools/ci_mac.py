"""Feeds WAV files to the speech worker at real speed, then lets the voice worker read one sentence. Prints times."""
import json, os, struct, subprocess, sys, threading, time, wave
import numpy as np
W = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "workers"); t = time.time()
P = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(W, "speech.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
while (e := json.loads(P.stdout.readline()))["t"] != "ready": print(e)
print(f"ready after {time.time() - t:.1f} s"); xs = [np.zeros(8000, "f4")]
for f in sys.argv[1:]:
    w = wave.open(f); assert (w.getframerate(), w.getnchannels()) == (16000, 1); xs += [np.frombuffer(w.readframes(w.getnframes()), "<i2").astype("f4") / 32768, np.zeros(20000, "f4")]
x = np.concatenate(xs + [np.zeros(16000, "f4")]); t0 = time.time()
def feed():
    for i in range(0, len(x) - 512, 512):
        d = t0 + i / 16000 - time.time()
        if d > 0: time.sleep(d)
        P.stdin.write(x[i:i+512].tobytes()); P.stdin.flush()
    P.stdin.close()
threading.Thread(target=feed, daemon=True).start()
for l in P.stdout:
    e = json.loads(l); print(f"{time.time() - t0:6.2f}", e["t"], f"+{time.time() - t0 - e['end'] / 16000:.2f}s" if "end" in e else "", e.get("lang", ""), e["text"], flush=True)
print("speech worker ended with", P.wait())
t = time.time(); P = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(W, "tts.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def frame(): i, n = struct.unpack("<Ii", P.stdout.read(8)); return n, P.stdout.read(max(n, 0) * 4)
assert frame()[0] == -1; print(f"voice ready after {time.time() - t:.1f} s")
P.stdin.write(json.dumps(dict(id=1, text="Công ty cho biết nhà máy mới sẽ mở vào mùa xuân tới.", voice="Adam")).encode() + b"\n"); P.stdin.flush(); t = time.time(); first, a = 0, b""
while (f := frame())[0] > 0: first = first or time.time() - t; a += f[1]
v = np.frombuffer(a, "<f4"); print(f"voice: first sound {first:.2f} s, {len(v) / 48000:.1f} s of speech made in {time.time() - t:.1f} s, level {np.sqrt((v * v).mean()):.3f}"); P.stdin.close(); print("voice worker ended with", P.wait())
