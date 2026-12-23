"""Speech recognition on a Mac: whisper.cpp on the graphics cores of the M chip. Same answers as faster-whisper gives on Windows."""
import os
import numpy as np
from pywhispercpp.model import Model, pw

class Mac:
    def __init__(self, path):
        gpu = os.environ.get("KD_ASR_GPU", "1") != "0"
        self.m = Model(path, redirect_whispercpp_logs_to=None, context_params=dict(use_gpu=gpu, flash_attn=gpu), print_progress=False, print_realtime=False, print_timestamps=False,
                       no_context=True, temperature_inc=0.0, greedy={"best_of": 1}, n_threads=4)
    def transcribe(self, x, lang=None, words=False):
        """Text, language, how sure the language is, average log probability, [(word, start, end)] in seconds."""
        sure = 1.0
        if len(x) < 17600: x = np.concatenate([x, np.zeros(17600 - len(x), "float32")])      # it refuses less than a second
        if lang is None: (lang, sure), _ = self.m.auto_detect_language(x)
        # The model always listens to 30 seconds. Told the real length, it needs only a fraction of the work; some spare room keeps it accurate.
        room = min(1500, max(512, int(len(x) / 16000 * 50) + 128))
        self.m.transcribe(x, language=lang, audio_ctx=room, token_timestamps=words, single_segment=not words, no_timestamps=not words)
        c, ps, raw = self.m._ctx, [], []
        for s in range(pw.whisper_full_n_segments(c)):
            for k in range(pw.whisper_full_n_tokens(c, s)):
                # A piece may end inside a letter. The binding cannot turn that into text, but its complaint carries the bytes.
                try: b = pw.whisper_full_get_token_text(c, s, k); b = b if isinstance(b, bytes) else b.encode()
                except UnicodeDecodeError as e: b = e.object
                if b.startswith((b"[_", b"<|")): continue
                d = pw.whisper_full_get_token_data(c, s, k); ps.append(np.log(max(d.p, 1e-9))); raw.append((b, d.t0 / 100, d.t1 / 100))
        text = b"".join(r[0] for r in raw).decode("utf-8", "replace").strip()
        return text, lang, float(sure), float(np.mean(ps)) if ps else -9.0, join(raw) if words else []

def join(raw):
    """Pieces of words to words. A piece may hold only a part of a letter. Chinese and Japanese have no spaces, so there each piece counts."""
    out, held, t0 = [], b"", 0.0
    for b, a, z in raw:
        if not held: t0 = a
        held += b
        try: s = held.decode("utf-8")
        except UnicodeDecodeError: continue
        held = b""
        if out and not s.startswith(" ") and (s[0].isascii() or out[-1][0][-1].isascii() or not s[0].isalpha()): out[-1] = (out[-1][0] + s, out[-1][1], z)
        else: out.append((s, t0, z))
    return out
