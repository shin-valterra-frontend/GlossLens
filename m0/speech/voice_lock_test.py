"""Do real people keep one Vietnamese voice each, of their own gender? Conversations are put together from LibriSpeech recordings (real readers, known gender).
  voice_lock_test.py FLAC_DIR [seeds: 1, about a minute]      the clause cuts are those of the recordings, 2 to 5 s each, as in the app"""
import collections, glob, os, sys, time, concurrent.futures as F
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "workers"))
import numpy as np, soundfile as sf
import diar
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")); SR = 16000
MEN = set("1272 174 2078 2086 2428 251 2803 2902 3000 3170 3752 422 5536 5694 6241 6295 652 777 8297".split())
# The genders come from the corpus's own SPEAKERS.TXT (ID | SEX | SUBSET | ...) when it is there; the list above is only a fallback for the training subsets.
_SP = os.path.join(R, "data", "librispeech", "LibriSpeech", "SPEAKERS.TXT")
if os.path.exists(_SP):
    _f = [l.split("|") for l in open(_SP, encoding="utf-8", errors="ignore") if l.strip() and not l.startswith(";")]
    MEN = {f[0].strip() for f in _f if len(f) > 2 and f[1].strip() == "M" and f[2].strip() == "test-clean"}
def load(d):
    s = collections.defaultdict(list)
    for f in sorted(glob.glob(d + "/*.flac")): s[os.path.basename(f).split("-")[0]].append(f)
    return s
def talk(S, cast, rng, turns, music=0.0):
    """Sound, and [(person, start, end)] for every clause."""
    x, plan, n, last = [np.zeros(8000, "f4")], [], 8000, None; pool = {c: [sf.read(f, dtype="float32")[0] for f in S[c]] for c in cast}; at = {c: [0, 0] for c in cast}
    for _ in range(turns):
        c = rng.choice([c for c in cast if c != last] if len(cast) > 1 and rng.random() < .8 else cast); last = c
        for _ in range(rng.integers(1, 4)):
            k, p = at[c]; y = pool[c][k % len(pool[c])]; ln = int(rng.uniform(1.2, 4.5) * SR); z = y[p:p+ln]; at[c] = [k, p + ln] if p + ln < len(y) - SR else [k + 1, 0]
            if len(z) < SR: continue
            z = z / (np.sqrt((z ** 2).mean()) + 1e-6) * 0.06; x.append(z.astype("f4")); plan.append((c, n, n + len(z))); n += len(z)
        g = int(rng.uniform(.1, .5) * SR); x.append(np.zeros(g, "f4")); n += g
    x = np.concatenate(x + [np.zeros(SR, "f4")]); return x + rng.normal(0, .0015, len(x)).astype("f4"), plan
CASTS = [("1 man", 1, 0), ("1 woman", 0, 1), ("man+woman", 1, 1), ("2 men", 2, 0), ("2 women", 0, 2), ("2 men+woman", 2, 1)]
def run(a):
    """Feeds one conversation in real order and asks for each clause as the translator does, 0.9 s after its end."""
    d, folder, name, m, w, seed = a; S = load(folder); rng = np.random.default_rng(seed); men = [c for c in S if c in MEN]; women = [c for c in S if c not in MEN]
    cast = [str(c) for c in list(rng.choice(men, m, False)) + list(rng.choice(women, w, False))]; x, plan = talk(S, cast, rng, 9); D = diar.Diarizer(os.path.join(R, "models", "diar"), threads=2); who = diar.People(D); got = []; fed = 0; spent = 0
    for c, a, b in plan:
        while fed < min(b + int(.9 * SR), len(x)): t = time.time(); D.push(x[fed:fed+512]); spent += time.time() - t; fed += 512
        got.append((c, a, b) + tuple(who.who(a, b)))
    return name, cast, got, spent / (len(x) / SR)
def cast():
    """The rule of Cast in crates/tts: a voice changes only when its gender is surely wrong."""
    M = [True, False, True, False, True, True, False, True, False, True, False, False]; given = {}
    def voice(who, g, sure):
        man = None if g is None else g == "male"
        if who in given and (not sure or man is None or M[given[who]] == man): return given[who]
        given.pop(who, None); fit = [v for v in range(len(M)) if man is None or M[v] == man]; given[who] = next((v for v in fit if v not in given.values()), fit[0]); return given[who]
    return voice, M
def score(got, cast, voice, M):
    said = [(c, voice(k, g, sure)) for c, _, _, k, g, sure in got]; wrong = sum(M[v] != (c in MEN) for c, v in said); jumps = 0; last = {}
    for c, v in said: jumps += c in last and last[c] != v; last[c] = v
    usual = {c: collections.Counter(v for q, v in said if q == c).most_common(1)[0][0] for c in {q for q, _ in said}}; off = sum(v != usual[c] for c, v in said); shared = len(usual) - len(set(usual.values())); return len(said), wrong, jumps, off, shared
if __name__ == "__main__":
    seeds = int(sys.argv[2]) if len(sys.argv) > 2 else 1; jobs = [(None, sys.argv[1], n, m, w, 100 * i + s) for i, (n, m, w) in enumerate(CASTS) for s in range(seeds)]; tot = collections.defaultdict(lambda: np.zeros(5)); load_ = []
    with F.ProcessPoolExecutor(6) as e:
        for name, people, got, l in e.map(run, jobs):
            r = score(got, people, *cast()); tot[name] += r; tot["all"] += r; load_.append(l)
            if "-v" in sys.argv: print(name, people, r, " ".join(f"{people.index(c)}:{k%100}{(g or '?')[0]}" for c, _, _, k, g, _ in got), flush=True)
    for n, r in tot.items(): print(f"{n:12} {int(r[0]):4} clauses, wrong gender {r[1]/r[0]*100:4.1f}%, voice changes {int(r[2]):3}, not in the person's own voice {r[3]/r[0]*100:4.1f}%, people who share a voice {int(r[4])}")
    print(f"load {np.mean(load_)*100:.0f}% of real time on 2 threads")
