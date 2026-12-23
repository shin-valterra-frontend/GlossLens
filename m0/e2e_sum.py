"""How far text and voice run behind the original, from the output of e2e.py.  e2e_sum.py FILE..."""
import re, sys
import numpy as np
for p in sys.argv[1:]:
    f, vi, first, drop = {}, {}, {}, set()
    for l in open(p, encoding="utf-8"):
        if not (m := re.match(r"\s*([\d.]+) (final|vi|voice)\s+(\d+) (.*)", l)): continue
        t, k, i, r = float(m[1]), m[2], int(m[3]), m[4]; n = re.match(r"(?:first audio, )?\+(\d+)ms", r)
        if k == "final": f[i] = t - int(n[1]) / 1000
        elif k == "vi": vi[i] = t
        elif "first audio" in r: first[i] = t
        elif "dropped" in r: drop.add(i)
    ids = sorted(f); start = {i: max(f.get(i - 1, f[i] - 2.4), f[i] - 14) for i in ids}; mid = {i: (start[i] + f[i]) / 2 for i in ids}; w = {i: f[i] - start[i] for i in ids}
    spoken = {}      # a clause read together with the one before it has no line of its own
    for i in ids: spoken[i] = first[i] if i in first else None if i in drop else spoken.get(i - 1)
    s = [i for i in ids if spoken[i]]; a = lambda q, x: np.average([x[i] - mid[i] for i in q], weights=[w[i] for i in q])
    print(f"{p}: {len(ids)} clauses, {len(drop)} without voice; any word waits {a([i for i in ids if i in vi], vi):.1f} s for its text, {a(s, spoken):.1f} s for its voice (clauses that were read)")
