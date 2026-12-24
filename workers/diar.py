"""Who is speaking, live: NVIDIA Nemotron 3 Diarization (streaming Sortformer) with NumPy and ONNX Runtime only.

  d = Diarizer(folder); d.push(samples)      16 kHz mono float32, any length
  d.who(start, end)                          -> speaker 0..7 who talks most in a stretch of the stream (samples), or None
  d.turns(start, end)                        -> [(speaker, start, end)], where the main speaker changes inside the stretch
  p = People(d); p.who(start, end)           -> (person, "male" | "female" | None, whether that is certain)

A person is more than the number the model gives: see `People`.

The speaker cache follows transformers' Nemotron3DiarizationSpeakerCache: up to 264 frames of 80 ms that keep every speaker's
voice, so that speaker 1 stays speaker 1, plus a queue with the newest frames. Speakers are numbered by when they first talk.
"""
import math, os, time
import numpy as np
SR, HOP, FFT, WIN, MEL, SUB, DIM = 16000, 160, 512, 400, 128, 8, 512
STEP = HOP * SUB            # samples in one 80 ms frame
CACHE, SPK, KEEP = 264, 8, 1500      # KEEP: frames of activity remembered, two minutes
BUDGET = CACHE // SPK - 1
SPLIT = 165.0               # Hz, between men's and women's usual pitch
HOLD = 40 * SR              # sound kept for a closer look at a clause

def mel_bank():
    """Slaney mel filters with slaney norm, as librosa makes them."""
    k = np.log(6.4) / 27; hz = lambda m: np.where(m >= 15, 1000 * np.exp(k * (m - 15)), m * 200 / 3)
    f = hz(np.linspace(0, 15 + np.log(SR / 2 / 1000) / k, MEL + 2)); b = np.linspace(0, SR / 2, FFT // 2 + 1)
    up = (b[None] - f[:-2, None]) / (f[1:-1] - f[:-2])[:, None]; down = (f[2:, None] - b[None]) / (f[2:] - f[1:-1])[:, None]
    return (np.maximum(0, np.minimum(up, down)) * (2 / (f[2:] - f[:-2]))[:, None]).astype("f4")

def bark(n=24, lo=120, hi=3800):
    m = lambda f: 2595 * np.log10(1 + f / 700); k = m(np.fft.rfftfreq(1024, 1 / SR)); c = np.linspace(m(lo), m(hi), n + 2)
    return np.array([np.clip(np.minimum((k - c[i]) / (c[i+1] - c[i]), (c[i+2] - k) / (c[i+2] - c[i+1])), 0, None) for i in range(n)])
BANDS, COS = bark(), np.cos(np.pi * np.arange(1, 14)[:, None] * (np.arange(24) + 0.5) / 24)
# Woman (+) or man (-): pitch (middle, lower and upper quarter, in octaves from 165 Hz) and thirteen numbers for the shape of the throat and mouth.
# Fitted to 140 readers in English, Japanese, Korean and Chinese with random microphones, rooms and noise (m0/speech/voice_lock_test.py).
SEX = np.array([2.703, 3.315, 1.775, 0.304, -0.517, 0.868, -2.542, 1.089, 5.065, 2.518, -1.453, 4.435, -9.485, 7.405, 0.618, 2.876, -0.152])
def sex(x):
    """How much a stretch of speech sounds like a woman (+) or a man (-), and how many seconds of voice that rests on."""
    n = 640
    if len(x) < n: return 0.0, 0.0
    x = x / (np.sqrt(np.mean(x ** 2)) + 1e-6) * 0.06; w = np.lib.stride_tricks.sliding_window_view(x, n)[::320]; w = w - w.mean(1, keepdims=True); e = (w * w).sum(1)
    a = np.fft.irfft(np.abs(np.fft.rfft(w, 2 * n)) ** 2)[:, :n] / (np.arange(n, 0, -1) / n); lo, hi = SR // 400, SR // 65; p = a[:, lo:hi]; top = p.max(1)      # the division undoes the fall towards long lags
    ok = (e > 0.02) & (top > 0.6 * a[:, 0]) & (e > 0.05 * np.percentile(e, 95))
    if ok.sum() < 10: return 0.0, 0.0
    peak = (p[:, 1:-1] >= 0.9 * top[:, None]) & (p[:, 1:-1] >= p[:, :-2]) & (p[:, 1:-1] >= p[:, 2:]); f = np.log2(SR / (lo + np.where(peak.any(1), peak.argmax(1) + 1, p.argmax(1))) / SPLIT)[ok]
    c = np.log(np.abs(np.fft.rfft(w[ok] * np.hanning(n), 1024)) ** 2 @ BANDS.T + 1e-8) @ COS.T / 24
    return float(np.r_[np.median(f), np.percentile(f, 25), np.percentile(f, 75), c.mean(0)] @ SEX[:-1] + SEX[-1]), float(ok.sum() * 0.02)

class Diarizer:
    def __init__(self, folder, chunk=9, ahead=4, fifo=60, period=54, threads=4):
        import onnxruntime as ort
        o = ort.SessionOptions(); o.intra_op_num_threads = threads; o.log_severity_level = 3; o.add_session_config_entry("session.intra_op.allow_spinning", "0")
        self.m = ort.InferenceSession(os.path.join(folder, "model_fp16.onnx"), o, providers=["CPUExecutionProvider"])
        self.chunk, self.ahead, self.fifo_len, self.period = chunk, ahead, fifo, period
        self.bank = mel_bank(); self.win = np.pad(np.hanning(WIN), (FFT - WIN) // 2).astype("f4"); self.reset()
    def reset(self):
        self.wave, self.at = np.zeros(FFT // 2 + 1, "f4"), -(FFT // 2 + 1)      # sound still needed; stream index of its first sample
        self.sound, self.sound0 = np.zeros(0, "f4"), 0; self.heard = (0, self.sound)      # the same sound once more, for a closer look
        self.next = 0                                                              # next 80 ms frame to score
        self.cache, self.cprob, self.fifo = np.zeros((0, DIM), "f4"), np.zeros((0, SPK), "f4"), np.zeros((0, DIM), "f4"); self.packed = False
        self.act = (0, np.zeros((0, SPK), "f4"))

    def forget(self):
        """New people from here on; the place in the stream stays."""
        self.cache, self.cprob, self.fifo, self.packed = self.cache[:0], self.cprob[:0], self.fifo[:0], False; self.act = (self.act[0], self.act[1] * 0)
    def _mel(self, n):
        """`n` mel frames that start at the next frame, windows centred as in one pass over everything."""
        o = self.next * STEP - FFT // 2 - self.at; x = self.wave[o-1:o + (n - 1) * HOP + FFT]; x = x[1:] - 0.97 * x[:-1]
        w = np.lib.stride_tricks.sliding_window_view(x, FFT)[::HOP] * self.win
        return np.log((np.abs(np.fft.rfft(w)) ** 2).astype("f4") @ self.bank.T + 2.0 ** -24)

    def push(self, x, late=0.0):
        """`late`: seconds of sound that are waiting. A step costs about the same for any length, so longer ones catch up; far behind, a stretch is left out."""
        x = np.asarray(x, "f4"); self.wave = np.concatenate([self.wave, x]); self.sound = np.concatenate([self.sound, x]); k = self.chunk * (1 if late < 1.5 else 3); n = k + self.ahead
        while self.at + len(self.wave) >= (self.next * SUB + n * SUB - 1) * HOP + FFT // 2:
            if late > 10: self._done(np.zeros((k, SPK), "f4"))
            else: self._step(n, k)

    def _step(self, n, size):
        old = np.concatenate([self.cache, self.fifo]); k = len(old)
        y, e, quiet = self.m.run(["logits", "chunk_embeds", "silence_embeds"], {"input_features": self._mel(n * SUB)[None], "cached_embeds": old[None], "attention_mask": np.ones((1, k + n), "i8")})
        p = (1 / (1 + np.exp(-y[0].astype("f4")))).reshape(-1, SUB, SPK).mean(1); new = p[k:k + size]
        fifo = np.concatenate([self.fifo, e[0, :size]])
        if len(fifo) > self.fifo_len:
            out = min(max(self.period, len(fifo) - self.fifo_len), len(fifo)); c = len(self.cache)
            cache = np.concatenate([self.cache, fifo[:out]]); prob = np.concatenate([self.cprob if self.packed else p[:c], p[c:c + out]]); fifo = fifo[out:]
            if len(cache) > CACHE: cache, prob = self._pack(cache, prob, quiet); self.packed = True
            self.cache, self.cprob = cache, prob
        self.fifo = fifo
        self._done(new)
    def _done(self, new):
        first, act = self.act; act = np.concatenate([act, new]); self.next += len(new); k = max(len(act) - KEEP, 0)
        self.act = (first + k, act[k:])         # replaced in one go: other threads read it while this one works
        cut = self.next * STEP - FFT // 2 - 1 - self.at; self.wave = self.wave[cut:]; self.at += cut
        cut = max(len(self.sound) - HOLD, 0); self.heard = (self.sound0 + cut, self.sound[cut:]); self.sound0, self.sound = self.heard

    def _pack(self, e, p, quiet):
        """Keeps the frames that say most about each speaker."""
        t = 0.25; a, b = np.log(np.maximum(p, t)), np.log(np.maximum(1 - p, t)); s = a - b + b.sum(1, keepdims=True) - math.log(0.5); on = p > 0.5
        s = np.where(on, s, -np.inf); good = s > 0; s = np.where(~good & on & (good.sum(0) >= BUDGET // 2), -np.inf, s); s[CACHE:] += 0.05
        for n, up in ((int(BUDGET * 0.75), 2 * math.log(2)), (int(BUDGET * 1.5), math.log(2))):
            i = np.argsort(-s, axis=0, kind="stable")[:n]; np.put_along_axis(s, i, np.take_along_axis(s, i, 0) + up, 0)
        s = np.concatenate([s, np.full((1, SPK), np.inf, "f4")]); e = np.concatenate([e, quiet[None]]); p = np.concatenate([p, np.zeros((1, SPK), "f4")])
        n = len(s); flat = s.T.reshape(-1); i = np.argsort(-flat, kind="stable")[:CACHE]; i = np.sort(np.where(np.isneginf(flat[i]), n * SPK, i))
        f = np.where(i == n * SPK, n - 1, i % n); return e[f], p[f]

    def _part(self, start, end):
        first, act = self.act; a = max(int(start // STEP) - first, 0); b = int(math.ceil(end / STEP)) - first; return first + a, act[a:max(b, a)]
    def who(self, start, end):
        _, p = self._part(start, end)
        if not len(p): return None
        s = np.where(p > 0.5, p, 0).sum(0); return int(np.argmax(s)) if s.max() > 0 else None
    def turns(self, start, end, least=0.4):
        """The main speaker over time. Interjections shorter than `least` seconds stay with whoever is talking."""
        a, p = self._part(start, end); out = []
        for i, q in enumerate(p):
            if q.max() < 0.5: continue
            s = int(np.argmax(q)); s = out[-1][0] if out and q[out[-1][0]] > 0.5 else s      # while both talk, the first one keeps the turn
            if out and out[-1][0] == s: out[-1][2] = i + 1
            else: out.append([s, i, i + 1])
        big = [t for t in out if (t[2] - t[1]) * STEP >= least * SR] or sorted(out, key=lambda t: t[1] - t[2])[:1]; r = []
        for s, i, j in big:
            if r and r[-1][0] == s: r[-1][2] = j
            else: r.append([s, i, j])
        return [(s, (a + i) * STEP, (a + j) * STEP) for s, i, j in r]
    def alone(self, s, start, end):
        """The sound of the frames in which speaker `s` talks and nobody else does."""
        first, p = self._part(start, end); o, x = self.heard
        if not len(p): return x[:0]
        rest = np.delete(p, s, 1).max(1); on = np.flatnonzero((p[:, s] > 0.6) & (rest < 0.35)); on = first + (on if len(on) >= 5 else np.flatnonzero(p[:, s] > 0.5)); q = [x[max(i * STEP - o, 0):max((i + 1) * STEP - o, 0)] for i in on]
        return np.concatenate(q) if q else x[:0]

class Person:
    def __init__(self, slot): self.slot, self.sum, self.sure, self.n, self.at = slot, 0.0, None, 0, 0
    def woman(self): return self.sure if self.sure is not None else None if self.sum == 0 else self.sum > 0
    def mean(self): return self.sum / max(self.n, 1e-6)
class People:
    """Keeps people apart and remembers them. The model numbers voices, but now and then it puts a man and a woman under one number, or hears a new
    person in a cough. Here every clause is weighed by itself, what is known of a person adds up, and once it is settled whether that is a man or a woman a single odd clause cannot change it."""
    SETTLED, TURNED = 2.0, 10.0       # weight (score times seconds) at which it is settled, and what it takes on the other side to admit a mistake
    def __init__(self, d): self.d, self.round, self.all, self.last = d, int(time.time()) // 10 % 40_000_000, [], None      # never the numbers of an earlier start
    def anew(self): self.d.forget(); self.round += 1; self.all, self.last = [], None
    def who(self, a, b):
        d = self.d; s = d.who(a, b)
        if s is None: return self._tell(self.last)
        x = d.alone(s, a, b); z, sec = sex(x); mine = [p for p in self.all if p.slot == s]
        if not mine:
            # Too little to call it a new person: it stays with whoever was talking, unless it clearly is somebody else.
            if self.last and len(x) < 0.7 * SR and a - self.last.at < 5 * SR and not (abs(z) > 3 and self.last.woman() is not None and (z > 0) != self.last.woman()): return self._tell(self.last, b)
            p = self._new(s)
        else:
            p = self.last if self.last in mine else max(mine, key=lambda p: p.at)
            # Far from how this person sounds, and on the other side: two people under one number.
            far = lambda p: sec >= 0.5 and p.n >= 0.8 and abs(z) > 2.5 and (z > 0) != (p.sum > 0) and abs(z - p.mean()) > (4.5 if abs(p.mean()) > 1 else 6.0)
            if far(p): p = min((q for q in mine if not far(q)), key=lambda q: abs(z - q.mean()), default=None) or (self._new(s) if abs(z) * sec > 2 else p)
            elif len(mine) > 1 and sec >= 0.5: p = min(mine, key=lambda q: abs(z - q.mean()) - (1.0 if q is p else 0.0))
        # A stretch of under 0.6 s of voice, or one over music or noise (sex() counts only clean voiced frames), says too little to count.
        if sec >= 0.6:
            w = min(sec, 4.0); p.sum += max(-5.0, min(5.0, z)) * w; p.n += w
            if abs(p.sum) >= (self.SETTLED if p.sure is None else self.TURNED) and p.n >= 1: p.sure = p.sum > 0
        return self._tell(p, b)
    def _new(self, s): p = Person(s); self.all.append(p); return p
    def _tell(self, p, at=None):
        if p is None: return self.round * 100, None, False
        if at is not None: p.at = at; self.last = p
        # The best guess so far is told; "sure" says whether it is settled. A kept voice is only changed once the gender is settled.
        w = p.woman(); return self.round * 100 + min(self.all.index(p), 99), None if w is None else "female" if w else "male", p.sure is not None
