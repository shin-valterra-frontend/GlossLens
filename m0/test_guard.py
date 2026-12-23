"""Kills the app while another app is turned down; the volume must come back by itself. Also checks a second copy refuses to run.
  test_guard.py speech.wav...   (sound goes to VB-Cable only)"""
import os, subprocess, sys, time
import numpy as np, soundfile as sf, sounddevice as sd
from scipy.signal import resample_poly
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); rel = lambda n: os.path.join(R, "target", "release", n)
xs = []
for f in sys.argv[1:]:
    x, sr = sf.read(f, dtype="float32"); x = x if x.ndim == 1 else x.mean(1); g = np.gcd(sr, 48000); xs += [resample_poly(x, 48000 // g, sr // g).astype("f4") * 0.8, np.zeros(33600, "f4")]
x = np.repeat(np.concatenate(xs)[:, None], 2, 1)
api = next(i for i, h in enumerate(sd.query_hostapis()) if "WASAPI" in h["name"])
dev = next(i for i, d in enumerate(sd.query_devices()) if d["hostapi"] == api and d["name"].startswith("CABLE Input") and d["max_output_channels"] >= 2)
vol = lambda: float(subprocess.run([rel("m0-audio.exe"), "vol", "--src", str(os.getpid())], capture_output=True, text=True).stdout.strip() or "nan")
kids = lambda p: subprocess.run(["powershell", "-NoProfile", "-c", f"(Get-CimInstance Win32_Process -Filter 'ParentProcessId={p}' | % {{ \"$($_.ProcessId):$($_.Name)\" }}) -join ' '"], capture_output=True, text=True).stdout.split()
alive = lambda ks: [k for k in ks if k.split(":")[0] in subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True).stdout.replace('"', "").split(",")]
env = dict(os.environ, KD_AUTO="on", KD_OUT="CABLE Input", KD_DUCK_PID=str(os.getpid()), KD_EXIT="100"); log = f"{R}/data/app.log"
p = subprocess.Popen([rel("glosslens.exe")], env=env); ok = True; t = time.time(); time.sleep(1)
rd = lambda: open(log, encoding="utf-8").read() if os.path.exists(log) else ""
while not all(k in rd() for k in ("speech ready", "voice ready", "capture started")):
    if time.time() - t > 60: p.kill(); raise SystemExit("did not start\n" + rd())
    time.sleep(.2)
q = subprocess.run([rel("glosslens.exe")], env=env, timeout=15); print("second copy left by itself, first still running:", q.returncode == 0 and p.poll() is None); ok &= p.poll() is None
ks = kids(p.pid); print("child processes", ks); sd.play(x, 48000, device=dev, loop=True, extra_settings=sd.WasapiSettings()); t = time.time(); v = 1.0
while time.time() - t < 45 and v > .5: v = vol(); time.sleep(.05)
print("turned down to", v); ok &= v <= .5
p.kill(); t = time.time(); w = v
while time.time() - t < 5 and w < .99: w = vol()
print(f"back to {w} after {time.time()-t:.2f}s"); ok &= w >= .99; time.sleep(4); left = alive(ks); print("left running:", left); ok &= not left
ok &= not os.path.exists(f"{R}/data/duck.journal"); print("PASS" if ok else "FAIL"); sys.exit(not ok)
