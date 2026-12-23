"""Clicks through the real window with a pretend mouse (KD_MOUSE), so the user's own pointer is left alone. Beside a copy that is in use it tests the window only; otherwise the voice too, through VB-Cable.   test_clicks.py OUT_DIR"""
import ctypes as c, os, subprocess, sys, time
from ctypes import wintypes as w
u = c.windll.user32; u.SetProcessDPIAware(); u.FindWindowW.restype = w.HWND; u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]; u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[1]); os.makedirs(O, exist_ok=True); P = f"{R}/data/user_prefs.toml"; M = f"{O}/mouse.txt"; L = f"{R}/data/app.log"
keep = open(P, encoding="utf-8").read() if os.path.exists(P) else ""; open(P, "w").write('voice = "Adam"\n'); open(M, "w").write("5 5 0")
UI = any(n in subprocess.run(["tasklist"], capture_output=True, text=True).stdout for n in ("glosslens.exe", "kinh-dich.exe")); print("window only, the app is in use" if UI else "with voice")
p = subprocess.Popen([f"{R}/target/release/glosslens.exe"], env=dict(os.environ, KD_MOUSE=M, KD_EXIT="45", KD_OUT="CABLE Input", **({"KD_UI_ONLY": "1"} if UI else {})))
rd = lambda: open(L, encoding="utf-8").read() if os.path.exists(L) else ""; time.sleep(1); t = time.time()
while ("window ready" if UI else "voice ready") not in rd() and time.time() - t < 30: time.sleep(.2)
found = []
@c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
def each(x, _):
    q = w.DWORD(); u.GetWindowThreadProcessId(w.HWND(x), c.byref(q)); b = c.create_unicode_buffer(50); u.GetWindowTextW(w.HWND(x), b, 50)
    if q.value == p.pid and b.value == "GlossLens": found.append(x)
    return True
u.EnumWindows(each, 0); h = found[0]; time.sleep(.5); r = w.RECT(); u.GetWindowRect(h, c.byref(r)); d = u.GetDpiForWindow(h) / 96; ok = True
def put(t):
    open(M + "~", "w").write(t)
    while True:                       # the app may be reading it this instant
        try: return os.replace(M + "~", M)
        except PermissionError: time.sleep(.002)
def at(x, y, down):
    X, Y = round(r.left + x * d), round(r.top + y * d); put(f"{X} {Y} {down}"); return round(x * d) | round(y * d) << 16
def press(x, y): at(x, y, 0); time.sleep(.12); l = at(x, y, 1); u.PostMessageW(h, 0x201, 1, l); time.sleep(.12)
def up(x, y): l = at(x, y, 0); u.PostMessageW(h, 0x202, 0, l); time.sleep(.3)
def click(x, y): press(x, y); up(x, y)
def pref(k): return next((l.split("=")[1].strip() for l in open(P, encoding="utf-8") if l.startswith(k + " ")), None)
def check(name, good): global ok; ok &= bool(good); print("ok  " if good else "FAIL", name, flush=True)
last = lambda k: next((l.split(k)[1].split()[0].strip(",") for l in reversed(rd().splitlines()) if k in l), None)
OPT, HIDE, X, DOTS = (560, 477), (680, 477), (760, 477), (912, 544)
click(*OPT); check("Tùy chọn opens the gallery", last("panel=") == "true"); click(*OPT); check("Đóng bảng closes it", last("panel=") == "false")
click(*OPT); click(*X); check("x closes the gallery and not the app", last("panel=") == "false" and p.poll() is None)
click(*OPT); click(1200, 900); check("a click elsewhere closes it", "clicked elsewhere" in rd() and last("panel=") == "false")
click(*OPT); u.PostMessageW(h, 0x100, 0x1B, 1 | 1 << 16); u.PostMessageW(h, 0x101, 0x1B, 0xC0010001); time.sleep(.3); check("Esc closes it", last("panel=") == "false")
click(*OPT); n = rd().count("first audio"); click(368, 260); t = time.time()
if not UI:
    while rd().count("first audio") == n and time.time() - t < 4: time.sleep(.05)
    check("▶ Mỹ Duyên speaks", rd().count("first audio") > n)
time.sleep(.6); check("▶ Mỹ Duyên chooses that voice", pref("voice") == '"Mỹ Duyên"')
press(351, 404)
for x in range(351, 520, 12): at(x, 404, 1); time.sleep(.03)
time.sleep(.15); up(520, 404); time.sleep(.6); check("slider dragged to the right end", pref("tone") == "100"); press(496, 404)
for x in range(496, 352, -12): at(x, 404, 1); time.sleep(.03)
at(353, 404, 1); time.sleep(.15); up(353, 404); time.sleep(.6); check("and back, caught at 0", pref("tone") == "0"); time.sleep(1)
click(*HIDE); check("Ẩn nút hides everything but the card", last("hidden=") == "true"); time.sleep(1.2); click(*DOTS); check("••• brings it back", last("hidden=") == "false")
click(*OPT)
size = lambda: tuple(float(v) for v in pref("size").strip("[]").split(",")); near = lambda a, b: all(abs(x - y) <= 3 for x, y in zip(a, b))
def pull(x, y, dx, dy):       # screen positions are taken once: the window itself moves when the left or top edge is pulled
    q = w.RECT(); u.GetWindowRect(h, c.byref(q)); r.left, r.top = q.left, q.top; press(x, y)
    for i in range(1, 9): at(x + dx * i / 8, y + dy * i / 8, 1); time.sleep(.03)
    time.sleep(.2); up(x + dx, y + dy); time.sleep(.6); b = w.RECT(); u.GetWindowRect(h, c.byref(b)); r.left, r.top = b.left, b.top; return round((b.left - q.left) / d), round((b.top - q.top) / d)
base = size() if pref("size") else (900, 102)
pull(940, 560, -300, 0); check(f"right edge: only narrower {size()}", near(size(), (600, 102)))
pull(300, 628, 0, 90); check(f"bottom edge: only taller {size()}", near(size(), (600, 192)))
pull(638, 716, 150, -60); check(f"corner: both at once {size()}", near(size(), (750, 132)))
m = pull(40, 580, -100, 0); check(f"left edge: wider to the left {size()} window {m}", near(size(), (850, 132)) and near(m, (-100, 0)))
q = w.RECT(); u.GetWindowRect(h, c.byref(q)); press(150, 560); at(230, 600, 1); time.sleep(.25); b = w.RECT(); u.GetWindowRect(h, c.byref(b)); up(230, 600); time.sleep(.6)
check(f"the card follows while it is dragged {b.left - q.left, b.top - q.top}, same size", near((b.left - q.left, b.top - q.top), (80 * d, 40 * d)) and near(size(), (850, 132)))
u.GetWindowRect(h, c.byref(q)); r.left, r.top = q.left, q.top
m = pull(400, 526, 0, 30); check(f"top edge: lower from the top {size()} window {m}", near(size(), (850, 102)) and near(m, (0, 30)))
pull(888, 626, -2000, -2000); check(f"smallest {size()}", near(size(), (280, 56))); pull(318, 580, 3000, 3000); check(f"largest {size()}", near(size(), (1380, 300)))
pull(1418, 824, -530, -198); t = 40 + (size()[0] - 588) / 2; click(t + 364, 477); click(t + 565, 477); p.wait(20); check("x closes the app", p.returncode == 0)
open(P, "w", encoding="utf-8").write(keep); print("PASS" if ok else "FAIL"); sys.exit(not ok)
