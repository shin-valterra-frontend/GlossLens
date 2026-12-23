"""Gathers everything the app needs into goi-cai/, to be copied to another Windows PC. Nothing is downloaded: the parts come from this PC.
Files that are already there with the same size are kept, so a second run is quick."""
import json, os, shutil, subprocess, sys
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); G = f"{R}/goi-cai"; K = f"{G}/GlossLens"
PY = sys.base_prefix; SP = f"{PY}/Lib/site-packages"; HUB = os.path.expanduser("~/.cache/huggingface/hub")
OL = os.path.dirname(shutil.which("ollama")); OM = os.environ.get("OLLAMA_MODELS") or os.path.expanduser("~/.ollama/models")
want = set()
def put(a, b):
    b = os.path.normpath(f"{K}/{b}"); want.add(b.lower())
    if os.path.isfile(b) and os.path.getsize(b) == os.path.getsize(a) and int(os.path.getmtime(b)) == int(os.path.getmtime(a)): return
    os.makedirs(os.path.dirname(b), exist_ok=True); shutil.copy2(a, b)
def tree(a, b, skip=()):
    for d, ds, fs in os.walk(a, followlinks=True):
        ds[:] = [x for x in ds if x not in skip and x != "__pycache__"]
        for f in fs:
            if f not in skip and not f.endswith((".pyc", ".pdb", ".lib")): put(f"{d}/{f}", f"{b}/{os.path.relpath(d, a)}/{f}")
# The app
for f in ("runtime.toml", "glass.tokens.toml"): put(f"{R}/{f}", f)
put(f"{R}/target/release/glosslens.exe", "glosslens.exe"); tree(f"{R}/assets", "assets"); tree(f"{R}/terminology", "terminology")
for f in ("model_fp16.onnx", "model_fp16.onnx_data"): put(f"{R}/models/diar/{f}", f"models/diar/{f}")
for f in ("speech.py", "tts.py", "subtitle.py", "mt.py", "clause.py", "diar.py", "lens.py"): put(f"{R}/workers/{f}", f"workers/{f}")
# Python without the parts only developers use, and only the packages that load while the workers run
for f in ("python.exe", "python3.dll", "python312.dll", "vcruntime140.dll", "vcruntime140_1.dll", "LICENSE.txt"): put(f"{PY}/{f}", f"python/{f}")
for f in ("msvcp140.dll", "msvcp140_1.dll"): put(f"{os.environ['SystemRoot']}/System32/{f}", f"python/{f}")
tree(f"{PY}/DLLs", "python/DLLs", ("tcl86t.dll", "tk86t.dll", "_tkinter.pyd")); tree(f"{PY}/Lib", "python/Lib", ("site-packages", "test", "tests", "idlelib", "tkinter", "ensurepip", "turtledemo", "lib2to3"))
PKG = """anyio av av.libs certifi click colorama ctranslate2 faster_whisper filelock h11 httpcore httpx huggingface_hub idna markdown_it mdurl numpy numpy.libs onnxruntime packaging pygments
 rich sea_g2p sniffio tokenizers tqdm vieneu vieneu_utils yaml _yaml""".split()
for p in PKG:
    if os.path.isdir(f"{SP}/{p}"): tree(f"{SP}/{p}", f"python/Lib/site-packages/{p}", ("tests",))
    elif p in ("av.libs", "numpy.libs", "_yaml"): pass
    else: raise SystemExit(f"package missing: {p}")
put(f"{SP}/typing_extensions.py", "python/Lib/site-packages/typing_extensions.py")
import importlib.metadata as M                      # version records and licences; some packages read them at start
for d in M.distributions(path=[SP]):
    p = str(d._path); n = {x.split("/")[0] for x in map(str, d.files or [])}
    if p.endswith(".dist-info") and n & (set(PKG) | {"typing_extensions.py"}): tree(p, f"python/Lib/site-packages/{os.path.basename(p)}")
# CUDA libraries for the recogniser
for f in os.listdir(f"{SP}/torch/lib"):
    if f.startswith(("cublas", "cudnn")) and f.endswith(".dll"): put(f"{SP}/torch/lib/{f}", f"cuda/{f}")
# Models: only the revision and the files in use
def hub(repo, keep=lambda f: True):
    d = f"{HUB}/models--{repo.replace('/', '--')}"; rev = open(f"{d}/refs/main").read().strip(); t = f"models/hub/{os.path.basename(d)}"; put(f"{d}/refs/main", f"{t}/refs/main")
    for a, _, fs in os.walk(f"{d}/snapshots/{rev}"):
        for f in fs:
            r = os.path.relpath(f"{a}/{f}", f"{d}/snapshots/{rev}").replace("\\", "/")
            if keep(r): put(os.path.realpath(f"{a}/{f}"), f"{t}/snapshots/{rev}/{r}")
hub("deepdml/faster-whisper-large-v3-turbo-ct2"); hub("pnnbao-ump/VieNeu-TTS-v3-Turbo", lambda f: not f.endswith((".safetensors", ".pt", ".bin", ".pth"))); hub("OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano-ONNX")
man = "manifests/registry.ollama.ai/library/gemma4/12b"; put(f"{OM}/{man}", f"models/ollama/{man}"); m = json.load(open(f"{OM}/{man}"))
for l in [m["config"], *m["layers"]]:
    b = "blobs/" + l["digest"].replace(":", "-")
    if os.path.isfile(f"{OM}/{b}"): put(f"{OM}/{b}", f"models/ollama/{b}")
put(f"{OL}/ollama.exe", "ollama/ollama.exe"); tree(f"{OL}/lib/ollama", "ollama/lib/ollama", ("rocm_v7_1",))
# Things from an earlier run that no longer belong
for d, _, fs in os.walk(K):
    for f in fs:
        p = os.path.normpath(f"{d}/{f}")
        if p.lower() not in want and not p.lower().startswith(os.path.normpath(f"{K}/data").lower()): os.remove(p)
shutil.copy2(f"{R}/target/release/Cai-GlossLens.exe", f"{G}/Cai-GlossLens.exe")
open(f"{G}/DOC-TRUOC.txt", "w", encoding="utf-8-sig").write("""GLOSSLENS - CÀI TRÊN MÁY WINDOWS KHÁC

1. Chép cả thư mục này (file Cai-GlossLens.exe và thư mục GlossLens) sang máy kia, qua ổ cứng rời hoặc mạng nội bộ.
2. Bấm đúp Cai-GlossLens.exe. Nếu Windows báo "Windows protected your PC", bấm More info rồi Run anyway, vì file chưa có chữ ký số.
3. Mở GlossLens trên màn hình.

Máy cần: Windows 11, card NVIDIA có khoảng 12 GB bộ nhớ trở lên với driver mới, 16 GB trống. Không cần mạng, không cần cài Python hay Ollama.
Gỡ: Settings > Apps > Installed apps > GlossLens.
""")
s = {}
for d, _, fs in os.walk(K):
    for f in fs: k = os.path.relpath(d, K).split(os.sep)[0]; s[k] = s.get(k, 0) + os.path.getsize(f"{d}/{f}")
print({k: f"{v/1e9:.2f} GB" for k, v in sorted(s.items(), key=lambda x: -x[1])}, f"total {sum(s.values())/1e9:.1f} GB")
