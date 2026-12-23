"""Who is speaking, live: NVIDIA Nemotron 3 Diarization (streaming Sortformer) with NumPy and ONNX Runtime only.

  d = Diarizer(folder); d.push(samples)      16 kHz mono float32, any length
  d.who(start, end)                          -> speaker 0..7 who talks most in a stretch of the stream (samples), or None
  d.turns(start, end)                        -> [(speaker, start, end)], where the main speaker changes inside the stretch
  d.gender(speaker)                          -> ("male" | "female" | None, pitch in Hz)

The speaker cache follows transformers' Nemotron3DiarizationSpeakerCache: up to 264 frames of 80 ms that keep every speaker's
voice, so that speaker 1 stays speaker 1, plus a queue with the newest frames. Speakers are numbered by when they first talk.
"""
import math, os
import numpy as np
SR, HOP, FFT, WIN, MEL, SUB, DIM = 16000, 160, 512, 400, 128, 8, 512
STEP = HOP * SUB            # samples in one 80 ms frame
CACHE, SPK, KEEP = 264, 8, 1500      # KEEP: frames of activity remembered, two minutes
BUDGET = CACHE // SPK - 1
SPLIT = 165.0               # Hz, between men's and women's usual pitch

def mel_bank():
    """Slaney mel filters with slaney norm, as librosa makes them."""
    k = np.log(6.4) / 27; hz = lambda m: np.where(m >= 15, 1000 * np.exp(k * (m - 15)), m * 200 / 3)
    f = hz(np.linspace(0, 15 + np.log(SR / 2 / 1000) / k, MEL + 2)); b = np.linspace(0, SR / 2, FFT // 2 + 1)
    up = (b[None] - f[:-2, None]) / (f[1:-1] - f[:-2])[:, None]; down = (f[2:, None] - b[None]) / (f[2:] - f[1:-1])[:, None]
    return (np.maximum(0, np.minimum(up, down)) * (2 / (f[2:] - f[:-2]))[:, None]).astype("f4")

def pitches(x):
    """Pitch of every 20 ms that has a clear one."""
    n, f = 640, []
    for k in range(0, len(x) - n + 1, 320):
        w = x[k:k+n] - x[k:k+n].mean(); e = float(w @ w)
        if e < 0.02: continue
        a = np.fft.irfft(np.abs(np.fft.rfft(w, 2 * n)) ** 2)[:n]; a = a / (np.arange(n, 0, -1) / n)      # undo the fall towards long lags
        lo, hi = SR // 400, SR // 65; p = a[lo:hi]; top = p.max()
        if top < 0.6 * a[0]: continue
        j = next(i for i in range(1, len(p) - 1) if p[i] >= 0.9 * top and p[i] >= p[i-1] and p[i] >= p[i+1]) if ((p[1:-1] >= 0.9 * top) & (p[1:-1] >= p[:-2]) & (p[1:-1] >= p[2:])).any() else int(np.argmax(p))
        f.append(SR / (lo + j))
    return f

class Diarizer:
    def __init__(self, folder, chunk=6, ahead=2, fifo=60, period=48, threads=4):
        import onnxruntime as ort
        o = ort.SessionOptions(); o.intra_op_num_threads = threads; o.log_severity_level = 3; o.add_session_config_entry("session.intra_op.allow_spinning", "0")
        self.m = ort.InferenceSession(os.path.join(folder, "model_fp16.onnx"), o, providers=["CPUExecutionProvider"])
        self.chunk, self.ahead, self.fifo_len, self.period = chunk, ahead, fifo, period
        self.bank = mel_bank(); self.win = np.pad(np.hanning(WIN), (FFT - WIN) // 2).astype("f4"); self.reset()
    def reset(self):
        self.wave, self.at = np.zeros(FFT // 2 + 1, "f4"), -(FFT // 2 + 1)      # sound still needed; stream index of its first sample
        self.sound, self.sound0 = np.zeros(0, "f4"), 0                             # the same sound once more, for the pitch
        self.next = 0                                                              # next 80 ms frame to score
        self.cache, self.cprob, self.fifo = np.zeros((0, DIM), "f4"), np.zeros((0, SPK), "f4"), np.zeros((0, DIM), "f4"); self.packed = False
        self.act = (0, np.zeros((0, SPK), "f4")); self.f0 = [[] for _ in range(SPK)]

    def forget(self):
        """New people from here on; the place in the stream stays."""
        self.cache, self.cprob, self.fifo, self.packed = self.cache[:0], self.cprob[:0], self.fifo[:0], False; self.act = (self.act[0], self.act[1] * 0); self.f0 = [[] for _ in range(SPK)]
    def _mel(self, n):
        """`n` mel frames that start at the next frame, windows centred as in one pass over everything."""
        o = self.next * STEP - FFT // 2 - self.at; x = self.wave[o-1:o + (n - 1) * HOP + FFT]; x = x[1:] - 0.97 * x[:-1]
        w = np.lib.stride_tricks.sliding_window_view(x, FFT)[::HOP] * self.win
        return np.log((np.abs(np.fft.rfft(w)) ** 2).astype("f4") @ self.bank.T + 2.0 ** -24)

    def push(self, x):
        x = np.asarray(x, "f4"); self.wave = np.concatenate([self.wave, x]); self.sound = np.concatenate([self.sound, x]); n = self.chunk + self.ahead
        while self.at + len(self.wave) >= (self.next * SUB + n * SUB - 1) * HOP + FFT // 2: self._step(n)

    def _step(self, n):
        old = np.concatenate([self.cache, self.fifo]); k = len(old)
        y, e, quiet = self.m.run(["logits", "chunk_embeds", "silence_embeds"], {"input_features": self._mel(n * SUB)[None], "cached_embeds": old[None], "attention_mask": np.ones((1, k + n), "i8")})
        p = (1 / (1 + np.exp(-y[0].astype("f4")))).reshape(-1, SUB, SPK).mean(1); new = p[k:k + self.chunk]
        fifo = np.concatenate([self.fifo, e[0, :self.chunk]])
        if len(fifo) > self.fifo_len:
            out = min(max(self.period, len(fifo) - self.fifo_len), len(fifo)); c = len(self.cache)
            cache = np.concatenate([self.cache, fifo[:out]]); prob = np.concatenate([self.cprob if self.packed else p[:c], p[c:c + out]]); fifo = fifo[out:]
            if len(cache) > CACHE: cache, prob = self._pack(cache, prob, quiet); self.packed = True
            self.cache, self.cprob = cache, prob
        self.fifo = fifo
        for i, q in enumerate(new):         # pitch of moments when exactly one person talks
            s = int(np.argmax(q)); a = (self.next + i) * STEP - self.sound0
            if q[s] > 0.8 and np.sort(q)[-2] < 0.2 and len(self.f0[s]) < 400 and a >= 0: self.f0[s] += pitches(self.sound[a:a + STEP])
        first, act = self.act; act = np.concatenate([act, new]); self.next += self.chunk; k = max(len(act) - KEEP, 0)
        self.act = (first + k, act[k:])         # replaced in one go: other threads read it while this one works
        cut = self.next * STEP - FFT // 2 - 1 - self.at; self.wave = self.wave[cut:]; self.at += cut
        cut = self.next * STEP - self.sound0; self.sound = self.sound[cut:]; self.sound0 += cut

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
    def gender(self, s):
        f = self.f0[s]
        if len(f) < 12: return None, None
        m = float(np.median(f)); return ("female" if m > SPLIT else "male"), m
