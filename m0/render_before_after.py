"""3x render of the button sheet: flat (top) and with depth (bottom)."""
import os, subprocess
from PIL import Image
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.join(R, "m0", "out", "button")
Image.open(f"{O}/bg.png").resize((3000, 1440), Image.LANCZOS).save(f"{O}/bg3.png")
for n, f in (("flat3", ["--flat"]), ("deep3", [])):
    subprocess.run([os.path.join(R, "target", "release", "button-sheet.exe"), f"{O}/bg3.png", f"{O}/{n}.png", "--dpr", "3", *f], check=True, cwd=R)
A, B = (Image.open(f"{O}/{n}.png").convert("RGB") for n in ("flat3", "deep3"))
im = Image.new("RGB", (1860, 1000)); im.paste(A.crop((60, 60, 1920, 560)), (0, 0)); im.paste(B.crop((60, 60, 1920, 560)), (0, 500)); im.save(f"{O}/before_after.png")
