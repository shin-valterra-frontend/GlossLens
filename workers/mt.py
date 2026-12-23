"""Translation through Ollama, shared by the listening worker (speech.py) and the reading worker (lens.py), and the choice of models for this computer."""
import json, os, re, subprocess, sys, time, urllib.request
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MAC = sys.platform == "darwin"
OLLAMA = os.path.join(ROOT, "ollama", "ollama" if MAC else "ollama.exe"); PACKED = os.path.isfile(OLLAMA)
HOST = "127.0.0.1:11539" if PACKED else "127.0.0.1:11434"      # its own port, so it never meets an Ollama already on the computer
NAMES = dict(vi="tiếng Việt", en="tiếng Anh", ja="tiếng Nhật", zh="tiếng Trung", ko="tiếng Hàn", fr="tiếng Pháp", de="tiếng Đức", es="tiếng Tây Ban Nha")
ALLOWED = ("vi", "en", "zh", "de", "ja", "fr", "ko")      # the only source languages that are translated and read out; any other is skipped
HAN = dict(vi="越南语", en="英语", ja="日语", zh="中文", ko="韩语", fr="法语", de="德语", es="西班牙语")
SMALL, BIG = "glosslens-index", "gemma4:e4b" if MAC else "gemma4:12b"

def video_memory():
    """GB on the largest NVIDIA card, 0 without one."""
    try:
        o = subprocess.run(["nvidia-smi", "--query-gpu=memory.total", "--format=csv,noheader,nounits"], capture_output=True, text=True, timeout=10, **({} if MAC else dict(creationflags=0x08000000))).stdout
        return max(int(x) for x in o.split()) / 1024
    except Exception: return 0.0
def tier(gb):
    """Models for a computer with this much graphics memory. Speech, voices and a browser need room beside the translator."""
    if MAC: return dict(asr=None, device="mac", mt=BIG)
    turbo = "deepdml/faster-whisper-large-v3-turbo-ct2"
    if gb >= 11: return dict(asr=turbo, device="cuda", mt=BIG)
    if gb >= 5: return dict(asr=turbo, device="cuda", mt=SMALL)
    return dict(asr="Systran/faster-whisper-small", device="cuda" if gb >= 3 else "cpu", mt=SMALL)
NOTE = os.path.join(ROOT, "data", "models.json")
def slow():
    """The big translator proved too slow on this computer in an earlier run."""
    try: return json.load(open(NOTE, encoding="utf-8")).get("slow", False)
    except Exception: return False
def too_slow():
    try: json.dump(dict(slow=True), open(NOTE, "w", encoding="utf-8"))
    except OSError: pass
def installed():
    try: return {m["name"].removesuffix(":latest") for m in json.load(urllib.request.urlopen("http://" + HOST + "/api/tags", timeout=5))["models"]}
    except Exception: return None
def choose():
    t = tier(video_memory())
    if slow() and t["mt"] == BIG: t["mt"] = SMALL
    if os.environ.get("KD_MT"): t["mt"] = os.environ["KD_MT"]
    elif (have := installed()) and t["mt"] not in have: t["mt"] = next((m for m in (SMALL, BIG) if m in have), t["mt"])
    if os.environ.get("KD_ASR"): t["asr"] = os.environ["KD_ASR"]
    return t

mine = []
def wake():
    """Ollama normally starts with Windows. If it is not there, start it without a window. A packaged one ends with the app."""
    env = dict(os.environ, OLLAMA_HOST=HOST, OLLAMA_MODELS=os.path.join(ROOT, "models", "ollama"), OLLAMA_NO_CLOUD="1") if PACKED else None
    hide = {} if MAC else dict(creationflags=0x08000000 if PACKED else 0x09000000)
    try: mine.append(subprocess.Popen([OLLAMA if PACKED else "ollama", "serve"], env=env, cwd=ROOT if PACKED else None, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **hide))
    except OSError: pass
def post(body, timeout, tries=6):
    """Ollama answers 500 for a few seconds while it swaps models, so keep trying briefly."""
    for k in range(tries):
        try:
            r = urllib.request.Request("http://" + HOST + "/api/chat", json.dumps(body).encode(), {"Content-Type": "application/json"})
            return json.load(urllib.request.urlopen(r, timeout=timeout))
        except OSError as e:
            if k == tries - 1: raise
            if k == 0 and isinstance(getattr(e, "reason", None), ConnectionRefusedError): wake()
            time.sleep(1.0)
def load(model): post(dict(model=model, messages=[], keep_alive="30m", options=dict(num_ctx=2048)), 240)
def unload(model):
    try: post(dict(model=model, messages=[], keep_alive=0), 5, tries=1)
    except Exception: pass

def ask(model, system, text, past=(), to="vi", terms=(), timeout=30, room=200):
    """One translation. Gemma follows a written instruction; Index-Translate was trained on a fixed Chinese one and takes no other."""
    if "index" in model:
        head = "请将以下文本翻译为" + HAN.get(to, "越南语") + "，直接输出翻译结果，不要进行任何解释。\n"
        if terms: head = "".join(f"{a} 翻译成 {b}\n" for a, b in terms) + head
        wrap, msgs = (lambda t: head + t), []
    else:
        if terms: system += " Thuật ngữ bắt buộc dùng: " + "; ".join(f"{a} = {b}" for a, b in terms) + "."
        wrap, msgs = (lambda t: t), [dict(role="system", content=system)]
    for a, b in past: msgs += [dict(role="user", content=wrap(a)), dict(role="assistant", content=b)]
    msgs.append(dict(role="user", content=wrap(text)))
    r = post(dict(model=model, stream=False, think=False, keep_alive="30m", messages=msgs, options=dict(temperature=0, num_predict=room, num_ctx=2048)), timeout)
    return re.sub(r"\s+", " ", r["message"]["content"].strip().strip('"')).strip()

def ideas(t):
    """Takes the ** marks out and tells where they were. A phrase that was only repeated at the end is dropped."""
    out, at, places = "", 0, []
    for m in re.finditer(r"\*\*(.+?)\*\*", t):
        out += t[at:m.start()]; at = m.end(); p = m[1].strip()
        if p.rstrip(".").lower() in out.lower() and not t[at:].strip(" .") and re.search(r"[.!?]\s*$", out): out = out.rstrip(); continue
        if 1 < len(p.split()) <= 9: places.append([len(out), len(out) + len(p)])
        out += p
    return (out + t[at:]).replace("**", ""), places

def load_terms():
    """terminology/*.tsv: source <tab> translation <tab> note. A file whose name starts with _ is switched off."""
    d = os.path.join(ROOT, "terminology"); out = {}
    for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        if not f.endswith(".tsv") or f.startswith("_"): continue
        for l in open(os.path.join(d, f), encoding="utf-8-sig"):
            c = l.rstrip("\r\n").split("\t")
            if len(c) >= 2 and c[0].strip() and not l.startswith("#"): out[c[0].strip().lower()] = (c[0].strip(), c[1].strip() or c[0].strip())
    return out
TERMS = load_terms()
def terms_in(text):
    t = text.lower(); hit = []
    for k, v in TERMS.items():
        if (re.search(rf"(?<![a-z0-9]){re.escape(k)}(?:s|es)?(?![a-z0-9])", t) if k.isascii() else k in t): hit.append(v)
    return hit[:12]
