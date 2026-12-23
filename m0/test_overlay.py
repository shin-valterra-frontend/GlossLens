"""Transparency + click-through + capture exclusion, all at once. Clicks only its own windows."""
import ctypes, os, re, subprocess, sys, threading, time
from ctypes import wintypes
u = ctypes.windll.user32; u.SetProcessDPIAware()
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release")
class P:
    def __init__(s, *a):
        s.out = []; s.p = subprocess.Popen(a, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        threading.Thread(target=lambda: [s.out.append(l.strip()) for l in s.p.stdout], daemon=True).start()
    def wait(s, t, sec=8):
        e = time.time() + sec
        while time.time() < e:
            for l in s.out:
                if t in l: return l
            if s.p.poll() is not None: break
            time.sleep(.02)
        raise SystemExit(f"FAIL: no '{t}' in {s.out}")
    def cmd(s, c, reply=None): s.out.clear(); s.p.stdin.write(c + "\n"); s.p.stdin.flush(); return s.wait(reply or c)
def pixel(x):
    o = subprocess.run([f"{R}/m0-wgc.exe", "--x", str(x), "--y", "496", "--w", "8", "--h", "8", "--secs", "1"], capture_output=True, text=True).stdout
    return [int(v) for v in re.search(r"mean RGB \[(\d+), (\d+), (\d+)\]", o).groups()]
def pixels(): return [pixel(x) for x in (700, 900, 1100)]
def click(x, y):
    old = wintypes.POINT(); u.GetCursorPos(ctypes.byref(old)); u.SetCursorPos(x, y); time.sleep(.05)
    u.mouse_event(2, 0, 0, 0, 0); u.mouse_event(4, 0, 0, 0, 0); time.sleep(.25); u.SetCursorPos(old.x, old.y)
def near(a, b): return all(abs(p - q) <= 4 for i, j in zip(a, b) for p, q in zip(i, j))
G, MIX, BLUE = [0, 200, 0], [128, 100, 128], [0, 0, 255]
ok = True
def check(n, c, d=""):
    global ok; ok &= bool(c); print("PASS" if c else "FAIL", n, d, flush=True)
back = P(f"{R}/m0-overlay.exe", "backdrop"); back.wait("ready"); ov = None
try:
    ov = P(f"{R}/m0-overlay.exe", "overlay"); print(ov.wait("adapter")); ov.wait("ready"); time.sleep(.6)
    p = pixels(); check("transparency (clear, half, opaque)", near(p, [G, MIX, BLUE]), p)
    def clicks(n, want):
        for w in (ov, back): w.out.clear()
        for x in (700, 1100): click(x, 500)
        a, b = ov.out.count("overlay click"), back.out.count("backdrop click"); check(n, (a, b) == want, f"overlay {a}, app below {b}")
    clicks("control: clicks land on overlay before click-through", (2, 0))
    print(ov.cmd("through on")); time.sleep(.3)
    p = pixels(); check("still transparent with click-through", near(p, [G, MIX, BLUE]), p)
    print(ov.cmd("exclude on")); time.sleep(.3)
    p = pixels(); check("hidden from capture with all three on", near(p, [G, G, G]), p)
    clicks("clicks reach the app below with all three on", (0, 2))
    ov.cmd("fps", "fps"); time.sleep(2); print(ov.cmd("fps", "fps"), "with all three on")
    print(ov.cmd("exclude off")); time.sleep(.3)
    p = pixels(); check("visible again after exclusion is lifted", near(p, [G, MIX, BLUE]), p)
    print(ov.cmd("through off")); time.sleep(.2); clicks("overlay takes clicks again (control bar)", (2, 0))
finally:
    for w in (ov, back):
        if w:
            try: w.p.communicate("quit\n", timeout=5)
            except Exception: w.p.kill()
print("ALL PASS" if ok else "SOME FAILED"); sys.exit(not ok)
