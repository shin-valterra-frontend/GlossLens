if __import__("sys").argv[1:2] == ["--play"]:      # the player: a process of its own, so that the app under test is not a part of it
    import sys, numpy as np, sounddevice as sd
    sys.stdin.readline(); x = np.load(sys.argv[2]); sd.play(x, 48000, device=int(sys.argv[3]), extra_settings=sd.WasapiSettings()); sys.stdin.readline(); sys.exit()
"""End-to-end run of the real app without a sound from the speakers: everything goes through VB-Cable.
  e2e.py OUT_DIR wav...            PC audio mode
  e2e.py --mic OUT_DIR wav...      the cable's far end plays the part of the microphone"""
import os, subprocess, sys, time
import numpy as np, soundfile as sf, sounddevice as sd
from PIL import ImageGrab
from scipy.signal import resample_poly
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); a = sys.argv[1:]; mic = "--mic" in a; a = [x for x in a if x != "--mic"]
O, files = a[0], a[1:]; os.makedirs(O, exist_ok=True)
xs = []
for f in files:
    x, sr = sf.read(f, dtype="float32"); x = x if x.ndim == 1 else x.mean(1); g = np.gcd(sr, 48000); xs += [resample_poly(x, 48000 // g, sr // g).astype("f4") * 0.8, np.zeros(int(float(os.environ.get("GAP", 0.7)) * 48000), "f4")]
x = np.repeat(np.concatenate(xs)[:, None], 2, 1); T = len(x) / 48000
api = next(i for i, h in enumerate(sd.query_hostapis()) if "WASAPI" in h["name"])
dev = next(i for i, d in enumerate(sd.query_devices()) if d["hostapi"] == api and d["name"].startswith("CABLE Input") and d["max_output_channels"] >= 2)
np.save(f"{O}/play.npy", x); player = subprocess.Popen([sys.executable, __file__, "--play", f"{O}/play.npy", str(dev)], stdin=subprocess.PIPE, text=True)
env = dict(os.environ, KD_AUTO="on", KD_OUT="CABLE Input", KD_DUCK_PID=str(player.pid), KD_HEAR_PID=str(player.pid), KD_EXIT="190" if os.environ.get("KD_APP") else os.environ.get("SECS", "110"))
if mic: env["KD_MIC"] = "CABLE Output"; env["KD_SOURCE"] = "mic"
A = os.environ.get("KD_ROOT") or R; exe = os.path.join(A, "glosslens.exe") if A != R else os.path.join(R, "target", "release", "glosslens.exe")      # KD_ROOT: another build to compare with
if os.environ.get("KD_APP"):      # an installed copy, run as if this PC had no Python, no models and no Ollama
    A = os.path.abspath(os.environ["KD_APP"]); exe = next(e for e in (os.path.join(A, "glosslens.exe"), os.path.join(A, "bin", "glosslens.exe")) if os.path.isfile(e)); home = os.environ.get("KD_HOME") or os.path.join(os.path.abspath(O), "home"); os.makedirs(home, exist_ok=True)
    env = {k: v for k, v in env.items() if not k.upper().startswith(("HF_", "OLLAMA", "PYTHON", "CUDA", "TORCH", "XDG"))}
    env.update(PATH=r"C:\Windows\System32;C:\Windows;C:\Windows\System32\WindowsPowerShell\v1.0", USERPROFILE=home, HOME=home, APPDATA=home, LOCALAPPDATA=home)
A = os.path.abspath(A); log = f"{A}/data/app.log"
if "glosslens.exe" in subprocess.run(["tasklist"], capture_output=True, text=True).stdout: raise SystemExit("the app is already open (maybe in use): a test copy would close itself")
if os.path.exists(log): os.remove(log)
p = subprocess.Popen([exe], env=env); t = time.time()
rd = lambda: open(log, encoding="utf-8").read() if os.path.exists(log) else ""
time.sleep(1)
while not ("speech ready" in rd() and "voice ready" in rd() and "capture started" in rd()):
    if time.time() - t > 160 or p.poll() is not None: print(rd()); p.kill(); raise SystemExit("did not start")
    time.sleep(.2)
print(f"ready after {time.time()-t:.1f}s"); time.sleep(1); W, H = ImageGrab.grab().size
player.stdin.write("\n"); player.stdin.flush(); t = time.time(); n = 0
while time.time() - t < T + 7:
    if n < 6 and time.time() - t > (n + 0.8) * (T + 3) / 6: ImageGrab.grab(bbox=(W//2-500, H-340, W//2+500, H-50)).save(f"{O}/shot{n}.png"); n += 1
    time.sleep(.05)
v = subprocess.run([os.path.join(R, "target", "release", "m0-audio.exe"), "vol", "--src", str(player.pid)], capture_output=True, text=True).stdout.strip(); print("source volume at rest", v)
subprocess.run(["powershell", "-NoProfile", "-c", f"(Get-Process -Id {p.pid}).CloseMainWindow()"], capture_output=True)
player.kill()
try: p.wait(12); print("app closed cleanly", p.returncode)
except subprocess.TimeoutExpired: print("app did not close"); p.kill()
print(rd()); print("journal left:", os.path.exists(f"{A}/data/duck.journal"))
