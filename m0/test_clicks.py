"""Clicks through the real window with a pretend mouse (KD_MOUSE), so the user's own pointer is left alone. Beside a copy that is in use it tests the window only; otherwise the voice too, through VB-Cable.   test_clicks.py OUT_DIR"""
import ctypes as c, os, subprocess, sys, time
from ctypes import wintypes as w
u = c.windll.user32; u.SetProcessDPIAware(); u.FindWindowW.restype = w.HWND; u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]; u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[1]); os.makedirs(O, exist_ok=True); P = f"{R}/data/user_prefs.toml"; M = f"{O}/mouse.txt"; L = f"{R}/data/app.log"
keep = open(P, encoding="utf-8").read() if os.path.exists(P) else ""; open(P, "w").write('voice = "Adam"\n'); open(M, "w").write("5 5 0")
UI = "glosslens.exe" in subprocess.run(["tasklist"], capture_output=True, text=True).stdout; print("window only, the app is in use" if UI else "with voice")
p = subprocess.Popen([f"{R}/target/release/glosslens.exe"], env=dict(os.environ, KD_MOUSE=M, KD_EXIT="135", KD_OUT="CABLE Input", KD_DUCK_PID=str(os.getpid()), **({"KD_UI_ONLY": "1"} if UI else {})))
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
def press(x, y, hold=.12): at(x, y, 0); time.sleep(.12); l = at(x, y, 1); u.PostMessageW(h, 0x201, 1, l); time.sleep(hold)      # a hand rests longer before it pulls; on a busy computer the app looks at the mouse less often
def up(x, y): l = at(x, y, 0); u.PostMessageW(h, 0x202, 0, l); time.sleep(.3)
def click(x, y): press(x, y); up(x, y)
def pref(k): return next((l.split("=")[1].strip() for l in open(P, encoding="utf-8") if l.startswith(k + " ")), None)
def check(name, good): global ok; ok &= bool(good); print("ok  " if good else "FAIL", name, flush=True)
last = lambda k: next((l.split(k)[1].split()[0].strip(",") for l in reversed(rd().splitlines()) if k in l), None)
MODE, OPT, MARK, HIDE, X, DOTS = (141, 501), (574, 501), (692, 501), (798, 501), (878, 501), (912, 570)
click(*OPT); check("Tùy chọn opens the gallery", last("panel=") == "true"); click(*OPT); check("Đóng bảng closes it", last("panel=") == "false")
click(*OPT); click(*X); check("x closes the gallery and not the app", last("panel=") == "false" and p.poll() is None)
click(*OPT); click(1200, 900); check("a click elsewhere closes it", "clicked elsewhere" in rd() and last("panel=") == "false")
click(*OPT); u.PostMessageW(h, 0x100, 0x1B, 1 | 1 << 16); u.PostMessageW(h, 0x101, 0x1B, 0xC0010001); time.sleep(.3); check("Esc closes it", last("panel=") == "false")
click(*OPT); n = rd().count("first audio"); click(480, 347); t = time.time()
if not UI:
    while rd().count("first audio") == n and time.time() - t < 4: time.sleep(.05)
    check("▶ Mỹ Duyên speaks", rd().count("first audio") > n)
time.sleep(.6); check("▶ Mỹ Duyên chooses that voice", pref("voice") == '"Mỹ Duyên"')
# The panel is at 60, 20. Knobs: middle, and where a value lies on the arc.
import math
KN = dict(loud=(202, 182), keep=(490, 182), tone=(778, 182))
if not UI:       # a quiet sound of our own, to see its volume follow the knob
    import numpy as np, sounddevice as sd
    api = next(i for i, x in enumerate(sd.query_hostapis()) if "WASAPI" in x["name"]); dev = next(i for i, x in enumerate(sd.query_devices()) if x["hostapi"] == api and x["name"].startswith("CABLE Input") and x["max_output_channels"] >= 2)
    st = sd.OutputStream(48000, device=dev, channels=2, callback=lambda o, *_: o.fill(1e-4)); st.start()
vol = lambda: float(subprocess.run([f"{R}/target/release/m0-audio.exe", "vol", "--src", str(os.getpid())], capture_output=True, text=True).stdout.strip() or "nan")
def turn(name, a, b):
    X, Y = KN[name]; f = lambda v: (X + 50 * math.sin(math.radians(v * 2.7 - 135)), Y - 50 * math.cos(math.radians(v * 2.7 - 135))); press(*f(a), .3)
    for i in range(13): at(*f(a + (b - a) * i / 12), 1); time.sleep(.03)
    time.sleep(.4); up(*f(b)); time.sleep(.6)
turn("tone", 50, 100); check("background knob turned to the end", pref("tone") == "100"); turn("tone", 100, 50.7); check("and back, caught at 0", pref("tone") == "0")
turn("keep", 25, 70); v = None if UI else vol(); check(f"original sound kept by hand {pref('keep')}", pref("keep") in ("69", "70", "71"))
if not UI: time.sleep(2); a = vol(); check(f"other sound follows the knob at once {v:.2f}, then comes back {a:.2f}", abs(v - .70) < .03 and a > .99)
if True: click(490, 277); time.sleep(.6); check("Tự động goes back to the automatic level", pref("keep") is None)
turn("loud", 100, 40); check(f"voice turned down {pref('loud')}", pref("loud") in ("39", "40", "41")); click(202, 277); time.sleep(.6); check("Đặt lại puts it back", pref("loud") == "100")
click(161, 362); click(570, 348); time.sleep(.6); check("fonts page: Montserrat", pref("font") == '"montserrat"'); click(161, 392); click(570, 348); time.sleep(.6); check(f"colours page: {pref('look')}", pref("look") == '"violet"')
click(161, 422); click(440, 422); click(410, 333); time.sleep(.6); check(f"reply language {pref('reply')}", pref("reply") == '"en"'); check("buttons in English", pref("lang") == '"en"'); click(300, 333); check("and back in Vietnamese", last("lang=") == "vi"); click(161, 332); time.sleep(.7)
click(*HIDE); check("Ẩn nút hides everything but the card", last("hidden=") == "true"); time.sleep(1.2); click(*DOTS); check("the bars bring it back", last("hidden=") == "false")
def moved(): q = w.RECT(); u.GetWindowRect(h, c.byref(q)); r.left, r.top = q.left, q.top
click(*OPT); click(293, 347); time.sleep(.7); check("Tự khớp switches one voice for everybody on", pref("match_voices") == "false"); click(293, 347); click(*OPT)
click(*MARK); time.sleep(.6); check("Nhấn từ opens the same buttons for the subtitles", pref("sub_strip") == "true")
for i, n in enumerate(["bold", "pen", "none", "spotlight", "colour run", "glow", "skim"]): click(265 + 145 * (i % 4), 385 + 46 * (i // 4)); check(f"subtitles {i}: {n}", last("emphasis=") == str(i))
click(265, 385); click(747, 431); check("without main ideas, and the translator is told", "stress=[true, true, false]" in rd() and '"ideas":false' in open(f"{R}/data/live.json").read()); click(747, 431); check("with them again", '"ideas":true' in open(f"{R}/data/live.json").read()); time.sleep(.6); check("the page keeps its own choice", pref("emphasis") in (None, "0") and pref("stress") == "[true, true, false]"); click(*MARK)
was = (r.left, r.top); click(*MODE); time.sleep(.6); moved(); check("Đang nghe goes over to reading", last("mode=") == "reading")
click(276, 501); check("Đè dịch goes on to both languages", last("view=") == "1"); click(276, 501); click(276, 501); check("and round again", last("view=") == "0")
click(427, 501); check("Tạm dừng holds it", last("paused=") == "true"); click(427, 501); click(664, 572); time.sleep(.6); check("Trọn đoạn switches off", pref("snap") == "false"); click(664, 572)
for i, n in enumerate(["bold", "pen", "none", "spotlight", "colour run", "glow", "skim", "follow the pointer", "main points"]):
    click(130 + 145 * (i % 5), 1113 + 46 * (i // 5)); check(f"presentation {i}: {n}", last("emphasis=") == str(i))
click(130, 1113); click(757, 1159); check("main ideas on", "true, true, true" in rd()); click(757, 1159); click(477, 572); time.sleep(.6); check("Nhấn từ puts the row of buttons away", pref("strip") == "false"); click(477, 572)
click(675, 501); away = last("hidden="); time.sleep(1.2); click(780, 573); check("the bars bring the buttons back over a page", away == "true" and last("hidden=") == "false")
click(124, 501); time.sleep(.6); moved(); check("back to listening, at the old place", last("mode=") == "listening" and (r.left, r.top) == was)
click(*OPT)
size = lambda: tuple(float(v) for v in pref("size").strip("[]").split(",")); near = lambda a, b: all(abs(x - y) <= 3 for x, y in zip(a, b))
def pull(x, y, dx, dy):       # screen positions are taken once: the window itself moves when the left or top edge is pulled
    q = w.RECT(); u.GetWindowRect(h, c.byref(q)); r.left, r.top = q.left, q.top; press(x, y, .3)
    for i in range(1, 9): at(x + dx * i / 8, y + dy * i / 8, 1); time.sleep(.03)
    time.sleep(.4); up(x + dx, y + dy); time.sleep(.6); b = w.RECT(); u.GetWindowRect(h, c.byref(b)); r.left, r.top = b.left, b.top; return round((b.left - q.left) / d), round((b.top - q.top) / d)
base = size() if pref("size") else (900, 102)
pull(940, 586, -300, 0); check(f"right edge: only narrower {size()}", near(size(), (600, 102)))
pull(300, 654, 0, 90); check(f"bottom edge: only taller {size()}", near(size(), (600, 192)))
pull(638, 742, 150, -60); check(f"corner: both at once {size()}", near(size(), (750, 132)))
m = pull(40, 606, -100, 0); check(f"left edge: wider to the left {size()} window {m}", near(size(), (850, 132)) and near(m, (-100, 0)))
q = w.RECT(); u.GetWindowRect(h, c.byref(q)); press(150, 586, .3); at(230, 626, 1); time.sleep(.4); b = w.RECT(); u.GetWindowRect(h, c.byref(b)); up(230, 626); time.sleep(.6)
check(f"the card follows while it is dragged {b.left - q.left, b.top - q.top}, same size", near((b.left - q.left, b.top - q.top), (80 * d, 40 * d)) and near(size(), (850, 132)))
u.GetWindowRect(h, c.byref(q)); r.left, r.top = q.left, q.top
m = pull(400, 552, 0, 30); check(f"top edge: lower from the top {size()} window {m}", near(size(), (850, 102)) and near(m, (0, 30)))
pull(888, 652, -2000, -2000); check(f"smallest {size()}", near(size(), (280, 56))); pull(318, 606, 3000, 3000); check(f"largest {size()}", near(size(), (1380, 300)))
pull(1418, 850, -530, -198); t = 40 + (size()[0] - 842) / 2; click(t + 505, 501); click(t + 809, 501); p.wait(20); check("x closes the app", p.returncode == 0)
open(P, "w", encoding="utf-8").write(keep); print("PASS" if ok else "FAIL"); sys.exit(not ok)
