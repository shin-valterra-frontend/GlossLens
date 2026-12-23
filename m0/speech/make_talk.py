"""A made-up English podcast with known speakers, for tests: two Windows voices, and two more from VieNeu, which also reads English.
  make_talk.py OUT.wav [2|3]     also writes OUT.txt: start, end, speaker, text"""
import os, subprocess, sys, tempfile
import numpy as np, soundfile as sf
from scipy.signal import resample_poly
os.environ["HF_HUB_OFFLINE"] = "1"
L = [("David", "Welcome back to the show, everyone. Today we are talking about electric cars, because the market has changed a lot since last spring, and many of you asked us about it."),
     ("Zira", "Thanks for having me. Honestly, I did not expect prices to fall this fast, but when the new battery factories opened, the cost of a small car dropped by almost a third."),
     ("Adam", "I agree with most of that, although I think the charging network is still the biggest problem, especially for people who live in apartments and cannot plug in at home."),
     ("David", "So what would you tell someone who wants to buy one next year?"),
     ("Zira", "I would wait for the summer models, compare the real range in cold weather, and ask how long the battery is covered."),
     ("Adam", "And if you drive less than forty miles a day, a used car may be enough, which is what I bought for my son in 2024."),
     ("David", "That is a good point. We will take a short break, and then we will answer your questions.")]
out, n = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 3
lines = [l for l in L if n > 2 or l[0] != "Adam"]; d = tempfile.mkdtemp(); xs, rows, t = [], [], 0
vi = None
for i, (who, text) in enumerate(lines):
    f = os.path.join(d, f"{i}.wav")
    if who in ("David", "Zira"):
        subprocess.run(["powershell", "-NoProfile", "-c", f"Add-Type -A System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.SelectVoice('Microsoft {who} Desktop'); $s.Rate=1; $s.SetOutputToWaveFile('{f}'); $s.Speak('{text}'); $s.Dispose()"], check=True)
        x, sr = sf.read(f, dtype="float32")
    else:
        if vi is None: from vieneu.v3turbo import V3TurboVieNeuTTS as C; vi = C(backend="onnx", device="cpu", precision="int8")
        x, sr = np.concatenate([np.asarray(a, "f4").reshape(-1) for a in vi.infer_stream(text, voice=who, apply_watermark=False)]), 48000
    g = np.gcd(sr, 16000); x = resample_poly(x, 16000 // g, sr // g).astype("f4"); k = np.flatnonzero(np.abs(x) > 0.01); x = x[k[0]:k[-1]]; x *= 0.08 / np.sqrt((x * x).mean())
    rows.append(f"{t/16000:.2f}\t{(t+len(x))/16000:.2f}\t{who}\t{text}"); xs += [x, np.zeros(4000, "f4")]; t += len(x) + 4000
sf.write(out, np.concatenate(xs), 16000); open(os.path.splitext(out)[0] + ".txt", "w", encoding="utf-8").write("\n".join(rows)); print("\n".join(rows))
