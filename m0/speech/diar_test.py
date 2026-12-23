"""Checks workers/diar.py: against the reference in transformers, and on made-up conversations with known speakers.
  diar_test.py MODEL_DIR VOICES_DIR"""
import itertools, os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "workers"))
import numpy as np, soundfile as sf
from scipy.signal import resample_poly
from diar import *
M, V = sys.argv[1:3]
say = lambda v, i: resample_poly(sf.read(os.path.join(V, f"{v}_{i}.wav".replace(" ", "_")), dtype="float32")[0], 1, 3).astype("f4")
import torch
from transformers.models.nemotron3_diarization.processing_nemotron3_diarization import Nemotron3DiarizationProcessor  # noqa: F401
from transformers.models.nemotron_asr_streaming.feature_extraction_nemotron_asr_streaming import NemotronAsrStreamingFeatureExtractor as FE
x = np.concatenate([say("Adam", 0), say("Mỹ Duyên", 1)])
ref = FE(feature_size=128)(x, sampling_rate=16000, return_tensors="pt")["input_features"][0].numpy()
d = Diarizer(M); d.wave = np.concatenate([d.wave, x]); mine = d._mel(400); print("mel differs by at most", float(np.abs(mine[1:] - ref[1:400]).max())); assert np.abs(mine[1:] - ref[1:400]).max() < 0.02
ok = tot = 0
for cast in (["Adam", "Mỹ Duyên"], ["Adam", "Đức Trí"], ["Mỹ Duyên", "Trúc Ly"], ["Đức Trí", "Trúc Ly", "Quang Sơn"], ["Thái Sơn", "Mai Anh", "Mỹ Duyên"]):
    d.reset(); p = People(d); x, plan = [], []; n = 0; seq = [c for r in range(3) for c in (cast if r % 2 == 0 else cast[::-1])]
    for k, c in enumerate(seq): y = say(c, k % 3); plan.append((c, n, n + len(y))); x += [y, np.zeros(4000, "f4")]; n += len(y) + 4000
    x = np.concatenate(x + [np.zeros(16000, "f4")]); x = x + np.random.default_rng(0).normal(0, 0.002, len(x)).astype("f4"); t = time.time(); worst = 0
    for k in range(0, len(x), 512): t1 = time.time(); d.push(x[k:k+512]); worst = max(worst, time.time() - t1)
    t = time.time() - t; got = [d.who(a, b) for _, a, b in plan]; best = max(itertools.permutations(range(SPK), len(cast)), key=lambda m: sum(m[cast.index(c)] == g for (c, _, _), g in zip(plan, got)))
    good = sum(best[cast.index(c)] == g for (c, _, _), g in zip(plan, got)); ok += good; tot += len(plan)
    print(f"{' + '.join(cast):32} {good}/{len(plan)} turns  {dict((c, p.who(a, b)[1]) for c, a, b in plan)}  {len(x)/SR:.0f}s sound in {t:.1f}s, slowest step {worst*1000:.0f}ms", flush=True)
print(f"{ok}/{tot} turns right")
