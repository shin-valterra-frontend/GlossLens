"""Pictures of the reading mode for the README, from what m0/test_look.py took.   make_reading.py PICTURES_DIR"""
import os, sys
from PIL import Image
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs"); P = sys.argv[1]; BOX = (22, 462, 812, 1296)
at = lambda n: Image.open(f"{P}/{n}.png").convert("RGB").crop(BOX); small = lambda im: im.quantize(256, dither=Image.Dither.NONE)
small(at("original")).save(f"{D}/doc-truoc.png", optimize=True); small(at("e0_30")).save(f"{D}/doc-sau.png", optimize=True)
show = [("original", 1400), ("e0_0", 700), ("e0_30", 1700), ("e4_0", 1200), ("e5_0", 1200), ("e6_0", 1200), ("e5_-100", 1200), ("e8_-100", 1500)]
f = [at(n).resize((632, 667), Image.LANCZOS) for n, _ in show]; f[0].save(f"{D}/dang-doc.gif", save_all=True, append_images=f[1:], duration=[t for _, t in show], loop=0, optimize=True)
print({n: f"{os.path.getsize(f'{D}/{n}')/1e6:.2f} MB" for n in ("doc-truoc.png", "doc-sau.png", "dang-doc.gif")})
