"""Makes docs/demo.gif and the feature pictures of the README. The glass, buttons and subtitles are drawn by the app itself over
drawn scenery; nothing from a real screen or a real video is used.   make_demo.py WORK_DIR [vi|en]   vi also makes the short hero film,
the before and after pictures and the picture for links that people share   (needs a built target/release/glosslens.exe and ffmpeg)"""
import json, math, os, random, shutil, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[1]); os.makedirs(O, exist_ok=True)
EN_ = sys.argv[2:] == ["en"]; L = lambda vi, en: en if EN_ else vi; END = ".en" if EN_ else ""      # the words around the app; the subtitles stay Vietnamese
K = 2; W, H = 1600, 900; WW, WH = 1466, 1330; OX, OY = 310, 214; FPS = 12        # picture, app window, and where the window lies in the picture
F = lambda name, px: ImageFont.truetype(dict(play=f"{R}/assets/fonts/Montserrat-SemiBold.ttf", semi=f"{R}/assets/fonts/BeVietnamPro-SemiBold.ttf", text=f"{R}/assets/fonts/BeVietnamPro-SemiBold.ttf", mono="C:/Windows/Fonts/consola.ttf")[name], int(px * K))
def ramp(stops, h, w):
    y = np.linspace(0, 1, h)[:, None]; c = np.stack([np.interp(y[:, 0], [s[0] for s in stops], [s[1][i] for s in stops]) for i in range(3)], 1); return Image.fromarray(np.repeat(c[:, None], w, 1).astype("uint8"))
def scene(kind):
    w, h = (OX + WW) * K, (OY + WH) * K; rnd = random.Random(7)
    if kind == "lake":
        im = ramp([(0, (24, 28, 74)), (.22, (120, 62, 128)), (.36, (242, 132, 92)), (.42, (255, 196, 120)), (.44, (60, 60, 110)), (1, (14, 24, 52))], h, w); d = ImageDraw.Draw(im, "RGBA")
        g = Image.new("RGB", (w, h)); ImageDraw.Draw(g).ellipse([980 * K, 420 * K, 1220 * K, 660 * K], fill=(255, 190, 110)); im = Image.fromarray(np.clip(np.asarray(im).astype(int) + np.asarray(g.filter(ImageFilter.GaussianBlur(70 * K))).astype(int) // 2, 0, 255).astype("uint8")); d = ImageDraw.Draw(im, "RGBA")
        d.ellipse([1035 * K, 475 * K, 1165 * K, 605 * K], fill=(255, 232, 190))
        for base, amp, col, sd in [(610, 150, (92, 58, 118), 1), (640, 110, (58, 42, 96), 2), (668, 70, (30, 28, 66), 3)]:
            p = [(x * K, (base - amp * (.5 + .5 * math.sin(x / 170 + sd * 2)) * (.6 + .4 * math.sin(x / 61 + sd))) * K) for x in range(0, OX + WW + 20, 6)]; d.polygon([(0, 672 * K), *p, (w, 672 * K)], fill=col)
        d.rectangle([0, 672 * K, w, h], fill=(22, 32, 70))
        for _ in range(420):
            y = rnd.uniform(676, 900); x = rnd.gauss(1100, 40 + (y - 672) * .9) if rnd.random() < .55 else rnd.uniform(0, 1776); l = rnd.uniform(10, 70); d.line([x * K, y * K, (x + l) * K, y * K], fill=(255, 200, 140, rnd.randint(40, 150)), width=K)
        for _ in range(90): x, y = rnd.uniform(0, 1700), rnd.uniform(0, 260); r = rnd.uniform(.5, 1.5) * K; d.ellipse([x * K - r, y * K - r, x * K + r, y * K + r], fill=(255, 255, 255, rnd.randint(60, 190)))
        return im
    im = ramp([(0, (8, 40, 60)), (.5, (20, 100, 120)), (1, (10, 30, 60))], h, w); g = Image.new("RGB", (w, h)); d = ImageDraw.Draw(g)
    for _ in range(26): x, y, r = rnd.uniform(0, 1776), rnd.uniform(0, 1000), rnd.uniform(60, 190); d.ellipse([(x - r) * K, (y - r) * K, (x + r) * K, (y + r) * K], fill=rnd.choice([(255, 120, 90), (70, 200, 220), (250, 190, 80), (190, 90, 220), (60, 120, 240), (90, 220, 150)]))
    m = Image.fromarray(np.asarray(g.filter(ImageFilter.GaussianBlur(3 * K)).convert("L")).astype("uint8")).point(lambda v: 235 if v > 40 else 0).filter(ImageFilter.GaussianBlur(2 * K)); im.paste(g.filter(ImageFilter.GaussianBlur(2 * K)), (0, 0), m); return im
def shots(tag, back, steps):
    """Lets the app draw itself in each state; returns the pictures of its window."""
    px = np.asarray(back.crop((OX * K, OY * K, (OX + WW) * K, (OY + WH) * K)).convert("RGBA"))[:, :, [2, 1, 0, 3]].copy(); page = f"{O}/{tag}.bgra"; px.tofile(page)
    open(f"{O}/{tag}.jsonl", "w", encoding="utf-8").write("\n".join(json.dumps({"name": f"{tag}{i}", **({"lang": L("vi", "en")} if i == 0 else {}), **s}, ensure_ascii=False) for i, s in enumerate(steps)))
    P = f"{R}/data/user_prefs.toml"; keep = open(P, encoding="utf-8").read() if os.path.exists(P) else ""
    try: subprocess.run([f"{R}/target/release/glosslens.exe"], env=dict(os.environ, KD_UI_ONLY="1", KD_EXIT=str(int(6 + len(steps) * .9)), KD_PAGE=page, KD_SNAP=f"{O}/", KD_SNAP_SCALE=str(K), KD_STEPS=f"@{O}/{tag}.jsonl"), timeout=200)
    finally: open(P, "w", encoding="utf-8").write(keep)
    return [Image.open(f"{O}/{tag}{i}.png").convert("RGB") for i in range(len(steps))]
ease = lambda t: (t := max(0, min(1, t))) * t * (3 - 2 * t)
def shade(im, y, h):      # a soft dark band so that headlines read on any scenery
    a = np.asarray(im).astype(float); r = np.arange(a.shape[0]) / K; k = 1 - .55 * np.exp(-((r - y) / h) ** 2); return Image.fromarray((a * k[:, None, None]).astype("uint8"))
def head(im, text, sub="", t=1.0):
    im = shade(im, 95, 110); d = Image.new("RGBA", im.size); q = ImageDraw.Draw(d); dy = (1 - ease(t)) * 16
    q.text((W / 2 * K, (88 + dy) * K), text, font=F("play", 44), fill=(255, 255, 255, int(255 * ease(t))), anchor="mm")
    if sub: q.text((W / 2 * K, (146 + dy) * K), sub, font=F("text", 21), fill=(235, 240, 248, int(235 * ease(t))), anchor="mm")
    im.paste(d, (0, 0), d); return im
def pill(im, who, text, x, y, t, col, level=1.0, clock=0.0):      # who is speaking, with a moving wave
    d = Image.new("RGBA", im.size); q = ImageDraw.Draw(d); f = F("text", 21); w = q.textlength(text, font=f) / K + 190
    q.rounded_rectangle([x * K, y * K, (x + w) * K, (y + 54) * K], 27 * K, fill=(10, 14, 24, 190), outline=(255, 255, 255, 60), width=K)
    for i in range(12): a = 3 + 15 * level * abs(math.sin(clock * 9 + i * 1.7) * math.sin(clock * 3.1 + i)); q.line([(x + 24 + i * 6) * K, (y + 27 - a) * K, (x + 24 + i * 6) * K, (y + 27 + a) * K], fill=col, width=3 * K)
    q.text(((x + 108) * K, (y + 27) * K), who, font=F("semi", 20), fill=col, anchor="lm"); q.text(((x + 150) * K, (y + 27) * K), text[:int(len(text) * t + .5)], font=f, fill=(255, 255, 255), anchor="lm"); im.paste(d, (0, 0), d); return im
def meter(im, x, y, name, v, col, clock):
    q = ImageDraw.Draw(im, "RGBA"); q.rounded_rectangle([x * K, y * K, (x + 400) * K, (y + 92) * K], 22 * K, fill=(10, 14, 24, 180)); q.text(((x + 24) * K, (y + 24) * K), name, font=F("semi", 20), fill=(235, 240, 248), anchor="lm")
    for i in range(44): a = 1.5 + 22 * v * abs(math.sin(clock * 7 + i * .9) * math.sin(clock * 2.3 + i * .37)); q.line([(x + 26 + i * 8) * K, (y + 60 - a) * K, (x + 26 + i * 8) * K, (y + 60 + a) * K], fill=col, width=4 * K)
    return im
def paste(bg, win, t=1.0):
    im = bg.copy(); box = (OX * K, OY * K); w = win.crop((0, 0, (W - OX) * K, (H - OY) * K)); im.paste(Image.blend(bg.crop((*box, W * K, H * K)), w, ease(t)), box); return im

lake, dots = scene("lake"), scene("dots"); BG = [x.crop((0, 0, W * K, H * K)) for x in (lake, dots)]
EN = "This lake was carved by ice, twelve thousand years ago."; A, B = "Hồ này do băng đá tạo thành,\ncách đây mười hai nghìn năm.", "Mỗi mùa hè, đàn chim lại quay về,\nđúng vào tuần đầu tháng Sáu."
size = dict(w=900, h=102); a = shots("a", lake, [dict(size, on=True, tone=-22, look="blue", font="bevietnam", text=A, bare=True), dict(text=B)])
up = [round(-100 + 200 * i / 20) for i in range(21)]; T = "Xoay sang trái là tối,\nxoay sang phải là sáng."
b = shots("b", dots, [dict(size, on=True, panel=True, tab=0, look="blue", tone=-100, keep=-1)] + [dict(size, on=True, panel=True, tab=0, look="blue", font="bevietnam", keep=-1, loud=100, tone=v, text=T, voice="Adam") for v in up] + [dict(tone=-22, look=l, font=f, tab=t, voice=v, keep=k, text="Sáu màu, sáu phông chữ,\nmười hai giọng đọc.") for l, f, t, v, k in (("violet", "montserrat", 1, "Mỹ Duyên", 60), ("jade", "barlow", 2, "Trúc Ly", 10), ("pink", "bevietnam", 0, "Đức Trí", 40)) for _ in (0, 1)])[1:]     # taken twice, as the very first is: the first shows the colours still changing
c = shots("c", dots, [dict(size, on=True, mic=True, tone=-22, look="blue", font="bevietnam", text="Đang nghe", bare=True), dict(text="Hi, I will send you\nthe report next week.")])
frames = []; add = lambda im: frames.append(im.resize((1000, 562), Image.LANCZOS)); n = lambda s: int(s * FPS); still = {}
for i in range(n(2.4)): t = i / FPS; add(pill(head(BG[0].copy(), L("Video hay, mà toàn tiếng nước ngoài?", "Great video. Wrong language?"), t=t * 2.5), "EN", EN, 420, 196, t / 1.6, (120, 200, 255), clock=t))
for i in range(n(4.0)):
    t = i / FPS; im = paste(BG[0], a[0], t * 3) if t < 2.1 else paste(paste(BG[0], a[0]), a[1], (t - 2.1) * 5)
    add(im := pill(head(im, L("Phụ đề tiếng Việt, ngay trên video", "Vietnamese subtitles on top of any app"), L("Ngắt câu theo ý. Trong như kính. Kéo đi đâu cũng được.", "Split by meaning. Clear as glass. Drag it anywhere."), t * 2.5), "EN", EN if t < 2.1 else "And every summer, the birds return in the first week of June.", 420, 196, 1 if t < 2.1 else (t - 2.1) / 1.2, (120, 200, 255), clock=t))
for i in range(n(3.6)):
    t = i / FPS; k = ease((t - .5) * 2.5); im = head(paste(BG[0], a[1]), L("Đọc luôn bằng giọng Việt", "Read aloud in Vietnamese"), L("Tiếng gốc tự nhỏ lại khi đọc. Nhỏ đến đâu là do bạn xoay.", "The original steps back while the voice reads. You turn the knob."), t * 2.5); im = meter(im, 380, 300, L("Tiếng gốc", "Original sound"), 1 - .8 * k, (120, 200, 255), t); im = meter(im, 820, 300, L("Giọng Việt", "Vietnamese voice"), k, (255, 190, 110), t + 5); add(im); still["giong-doc"] = im
for i, x in enumerate([b[0]] * 5 + b[:21] + [b[20]] * 5): im = head(paste(BG[1], x), L("Tối, trong hay sáng: xoay là đổi", "Dark, clear or light: just turn it"), t=i / 5); add(im)
for x in b[22::2]:
    im = head(paste(BG[1], x), L("Chọn kiểu bạn thích", "Pick the look you like")); [add(im) for _ in range(9)]; still["tuy-chon"] = still.get("tuy-chon", im)
VN = "Chào anh, tuần sau em gửi báo cáo nhé."
for i in range(n(3.8)):
    t = i / FPS; im = head(paste(BG[1], c[0]) if t < 1.7 else paste(paste(BG[1], c[0]), c[1], (t - 1.7) * 5), L("Nói tiếng Việt, người kia nghe tiếng Anh", "Speak Vietnamese, they hear English"), L("Cắm micro, dịch hai chiều, đọc ra loa.", "Plug in a microphone. Both ways, out loud."), t * 2.5); add(im := pill(im, "VI", VN, 500, 300, t / 1.3, (255, 190, 110), 1 if t < 1.6 else .1, t)); still["micro"] = im
for i in range(n(3.4)):
    t = i / FPS; im = Image.blend(BG[0], Image.new("RGB", BG[0].size, (8, 14, 24)), .62 * ease(t * 3)); d = Image.new("RGBA", im.size); q = ImageDraw.Draw(d)
    q.text((800 * K, 330 * K), "GlossLens", font=F("play", 88), fill=(255, 255, 255), anchor="mm"); q.text((800 * K, 430 * K), L("Chạy hoàn toàn trên máy bạn. Miễn phí. Mã nguồn mở.", "Runs entirely on your PC. Free. Open source."), font=F("text", 28), fill=(225, 234, 245), anchor="mm")
    q.rounded_rectangle([330 * K, 520 * K, 1270 * K, 590 * K], 18 * K, fill=(0, 0, 0, 170), outline=(120, 200, 255, 160), width=K); q.text((800 * K, 555 * K), "git clone …/GlossLens.git; .\\GlossLens\\install.cmd", font=F("mono", 27), fill=(150, 220, 255), anchor="mm"); im.paste(d, (0, 0), d); add(im)
D = f"{R}/docs"; shutil.rmtree(f"{O}/f", ignore_errors=True); os.makedirs(f"{O}/f")
for i, f in enumerate(frames): f.save(f"{O}/f/{i:04}.png")
for k, im in still.items(): im.resize((W, H), Image.LANCZOS).quantize(256, dither=Image.Dither.FLOYDSTEINBERG).save(f"{D}/{k}{END}.png", optimize=True)
def film(folder, to): subprocess.run(["ffmpeg", "-v", "error", "-y", "-framerate", str(FPS), "-i", f"{folder}/%04d.png", "-filter_complex", "split[a][b];[a]palettegen=max_colors=200:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle", to], check=True)
film(f"{O}/f", f"{D}/demo{END}.gif")
print(len(frames) / FPS, "s", {f: f"{os.path.getsize(f'{D}/{f}')/1e6:.1f} MB" for f in os.listdir(D)})
if not EN_:
    EN2 = "And every summer, the birds return in the first week of June."; H_ = f"{O}/h"; shutil.rmtree(H_, ignore_errors=True); os.makedirs(H_); blue = (120, 200, 255); N = n(7.0)
    for i in range(N):      # silent and without a headline, so that it needs no language; ends as it begins
        t = i / FPS; out = ease((t - 6.5) * 2.2); im = BG[0] if t < .9 else paste(BG[0], a[0], (t - .9) * 3) if t < 3.6 else paste(paste(BG[0], a[0]), a[1], (t - 3.6) * 5)
        im = pill(im.copy(), "EN", EN if t < 3.2 else EN2, 420, 196, min(1, .25 + t / 1.6) if t < 3.2 else (t - 3.2) / 1.4, blue, clock=t); im = Image.blend(im, pill(BG[0].copy(), "EN", EN, 420, 196, .25, blue, clock=0), out) if out else im
        im.resize((1000, 562), Image.LANCZOS).save(f"{H_}/{i:04}.png")
    film(H_, f"{D}/hero.gif"); flat = lambda im, name, wh=(1200, 675): im.resize(wh, Image.LANCZOS).quantize(256, dither=Image.Dither.FLOYDSTEINBERG).save(f"{D}/{name}.png", optimize=True)
    say = lambda im: pill(im, "EN", EN, 420, 196, 1, blue, clock=1.3); flat(say(BG[0].copy()), "nghe-truoc"); flat(say(paste(BG[0], a[0])), "nghe-sau")
    og = shade(paste(BG[0], a[0]), 250, 210); q = ImageDraw.Draw(og); q.text((800 * K, 205 * K), "GlossLens", font=F("play", 104), fill=(255, 255, 255), anchor="mm")
    q.text((800 * K, 310 * K), "Live Vietnamese subtitles and voice for anything your PC plays", font=F("text", 33), fill=(235, 240, 248), anchor="mm"); q.text((800 * K, 362 * K), "Runs on your own computer. Free and open source.", font=F("text", 26), fill=(200, 214, 232), anchor="mm")
    og.crop((0, 60 * K, 1600 * K, 900 * K)).resize((1200, 630), Image.LANCZOS).save(f"{D}/og.png", optimize=True)
s = Image.new("RGB", (1500, 282 * 4))
for j in range(12): s.paste(frames[int((j + .6) * len(frames) / 12)].resize((500, 281)), (j % 3 * 500, j // 3 * 282))
s.save(f"{O}/sheet.png")
