"""Speech worker: 16 kHz mono float32 PCM on stdin, one JSON event per line on stdout.

  ready                                     models are loaded
  partial {id, text}                        words so far, still changing
  final   {id, text, lang, end}             sentence closed; `end` is the stream sample where speech stopped
  vi      {id, text, end, ms, lang}         translation of a final; lang is not "vi" when answering through the microphone
  error   {text}
Runs as its own process so that a crash here never takes the app down; the app restarts it.
"""
import json, os, queue, re, subprocess, sys, threading, time, urllib.request, zlib
os.environ.setdefault("HF_HUB_OFFLINE", "1")
import numpy as np
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MAC = sys.platform == "darwin"
if MAC: pass
elif os.path.isdir(CUDA := os.path.join(ROOT, "cuda")):       # packaged copy
    import ctypes, glob
    os.add_dll_directory(CUDA); os.environ["PATH"] = CUDA + os.pathsep + os.environ.get("PATH", "")
    for f in sorted(glob.glob(os.path.join(CUDA, "*.dll"))): ctypes.WinDLL(f)
else: import torch  # noqa: F401  puts the CUDA libraries on the DLL path
from faster_whisper import WhisperModel
OLLAMA = os.path.join(ROOT, "ollama", "ollama" if MAC else "ollama.exe"); PACKED = os.path.isfile(OLLAMA)
HOST = "127.0.0.1:11539" if PACKED else "127.0.0.1:11434"      # its own port, so it never meets an Ollama already on the computer
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from subtitle import cues
from faster_whisper.vad import get_vad_model

SR, F = 16000, 512
END_SILENCE = 0.45      # quiet that closes a finished sentence
HANG_SILENCE = 0.95     # quiet that closes a sentence that sounds unfinished, so that thoughts are not cut in half
MAX_LEN = 12.0          # speech with no sentence end at all is cut at a comma, or at its quietest moment
PARTIAL_EVERY = 0.7
MODEL = os.environ.get("KD_ASR", "deepdml/faster-whisper-large-v3-turbo-ct2")
GGML = os.environ.get("KD_GGML", os.path.join(ROOT, "models", "ggml-large-v3-turbo-q5_0.bin"))      # the same model, for the Mac
MT = os.environ.get("KD_MT", "gemma4:e4b" if MAC else "gemma4:12b")
NAMES = dict(en="tiếng Anh", ja="tiếng Nhật", zh="tiếng Trung", ko="tiếng Hàn")
SYS = ("Bạn là phiên dịch viên phụ đề. Dịch câu người dùng đưa sang tiếng Việt tự nhiên, ngắn gọn, đúng nghĩa, có dấu phẩy ở chỗ ngắt ý. "
       "Nếu câu dài thì tách thành hai câu ngắn rõ nghĩa. Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch, không giải thích.")
REPLY = ("Bạn là phiên dịch viên. Dịch câu tiếng Việt người dùng đưa sang {} tự nhiên, lịch sự, đúng nghĩa. "
         "Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch, không giải thích, không phiên âm.")
def settings():
    """Written by the app whenever the source or the reply language changes."""
    try: return json.load(open(os.environ["KD_LIVE"], encoding="utf-8"))
    except Exception: return {}
out_lock = threading.Lock()
def emit(t, **k):
    with out_lock: sys.stdout.write(json.dumps(dict(t=t, **k), ensure_ascii=False) + "\n"); sys.stdout.flush()

audio = queue.Queue()
def reader():
    while True:
        b = sys.stdin.buffer.read(F * 4)
        if len(b) < F * 4: audio.put(None); return
        audio.put(np.frombuffer(b, "<f4"))

def load_terms():
    """terminology/*.tsv: source <tab> translation <tab> note. A file whose name starts with _ is switched off."""
    d = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "terminology"); out = {}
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

jobs, warm, mine = queue.Queue(), threading.Event(), []
def wake_ollama():
    """Ollama normally starts with Windows. If it is not there, start it without a window. A packaged one ends with the app."""
    env = dict(os.environ, OLLAMA_HOST=HOST, OLLAMA_MODELS=os.path.join(ROOT, "models", "ollama"), OLLAMA_NO_CLOUD="1") if PACKED else None
    hide = {} if MAC else dict(creationflags=0x08000000 if PACKED else 0x09000000)
    try: mine.append(subprocess.Popen([OLLAMA if PACKED else "ollama", "serve"], env=env, cwd=ROOT if PACKED else None, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **hide))
    except OSError: pass

def ask(body, timeout, tries=6):
    """Ollama answers 500 for a few seconds while it swaps models, so keep trying briefly."""
    for k in range(tries):
        try:
            r = urllib.request.Request("http://" + HOST + "/api/chat", json.dumps(body).encode(), {"Content-Type": "application/json"})
            return json.load(urllib.request.urlopen(r, timeout=timeout))
        except OSError as e:
            if k == tries - 1: raise
            if k == 0 and isinstance(getattr(e, "reason", None), ConnectionRefusedError): wake_ollama()
            time.sleep(1.0)

def translator():
    past, heard = [], "en"   # heard: last foreign language, the one to answer in
    def body(msgs, n=200): return dict(model=MT, stream=False, think=False, keep_alive="30m", messages=msgs, options=dict(temperature=0, num_predict=n, num_ctx=2048))
    # Load now and translate a few made-up sentences, short and long, with history: on a computer that never ran the model the graphics
    # driver prepares each part at its first use, which can take a minute, and that must not hit the first real sentence.
    try:
        ask(dict(model=MT, messages=[], keep_alive="30m", options=dict(num_ctx=2048)), 240); m = [dict(role="system", content=SYS)]
        for a in ("Good morning.", "The company said its new factory will open next spring and employ about two thousand people from the area.", "He never called back, but we waited all evening anyway.") if PACKED else ("Good morning.",):
            m.append(dict(role="user", content=a)); m.append(dict(role="assistant", content=ask(body(m), 240)["message"]["content"]))
    except Exception as e: emit("error", text=f"Chưa mở được model dịch: {e}")
    warm.set()
    while (j := jobs.get()) is not None:
        i, text, lang, end = j; t0 = time.time(); live = settings(); to = "vi"
        if lang != "vi": heard = lang if lang in NAMES else heard
        elif live.get("mic"): to = live.get("reply", "auto"); to = heard if to == "auto" else to
        else: emit("vi", id=i, text=text, cues=cues(text), end=end, ms=0, same=True); continue
        sys_ = SYS if to == "vi" else REPLY.format(NAMES[to])
        if to == "vi" and (h := terms_in(text)): sys_ += " Thuật ngữ bắt buộc dùng: " + "; ".join(f"{a} = {b}" for a, b in h) + "."
        msgs = [dict(role="system", content=sys_)]
        for a, b in past[-2:] if to == "vi" else []: msgs += [dict(role="user", content=a), dict(role="assistant", content=b)]
        msgs.append(dict(role="user", content=text))
        try:
            vi = ask(body(msgs), 30)["message"]["content"].strip().strip('"')
            vi = re.sub(r"\s+", " ", vi)
        except Exception as e: emit("error", text=f"Không dịch được: {e}"); continue
        if to == "vi": past.append((text, vi)); del past[:-2]
        emit("vi", id=i, text=vi, cues=cues(vi) if vi else [], end=end, ms=round((time.time() - t0) * 1000), lang=to)

ENDS, COMMAS = ".?!…。？！", ",;:，、；："
SENTENCE = re.compile(r"(?:[a-zà-ỹ0-9\"')]{2}[.?!…]\s|[。？！])")
TAIL = dict(ja=5, zh=4, ko=7)       # letters after the sentence end that prove the next one has begun
GHOST = {"you", "thank you", "thanks for watching", "thank you for watching", "bye", "ご視聴ありがとうございました", "谢谢观看", "시청해주셔서 감사합니다"}
def muted(x): return bool(((x != 0) & (np.abs(x) < 1e-11)).any())   # what the app sends while its own voice is playing in microphone mode
def is_ghost(text, no_speech):
    """Whisper invents these over music and noise. Real ones are kept when it is sure that someone spoke."""
    t = text.lower().strip(" .!?。！,")
    return t == "you" or (t in GHOST and no_speech > 0.1)

def main():
    sure, clipped = 1.0, False      # how certain the language is; whether the start of the sentence was lost to our own voice
    vad = get_vad_model()
    if MAC: from whisper_mac import Mac; m = Mac(GGML)
    else: m = WhisperModel(MODEL, device="cuda", compute_type=os.environ.get("KD_ASR_TYPE", "int8_float16"))
    def asr(x, lang=None, words=False):
        """Text and language, plus [(word, start, end)] in seconds when asked."""
        nonlocal sure
        if MAC:
            text, l, p, avg, w = m.transcribe(x, lang, words)
            if lang is None: sure = p
            if avg < -1.0 or len(zlib.compress(text.encode())) * 2.6 < len(text.encode()) or is_ghost(text, 1.0 if avg < -0.3 else 0.0): return "", l, []
            return text, l, w
        s, info = m.transcribe(x, language=lang, beam_size=1, condition_on_previous_text=False, without_timestamps=not words, word_timestamps=words)
        if lang is None: sure = info.language_probability
        s = [q for q in s if q.no_speech_prob < 0.6 and q.avg_logprob > -1.0 and q.compression_ratio < 2.6]
        text = "".join(q.text for q in s).strip()
        if is_ghost(text, max((q.no_speech_prob for q in s), default=0)): return "", info.language, []
        return text, info.language, [(w.word, w.start, w.end) for q in s for w in q.words] if words else []
    asr(np.zeros(SR, "float32"), "en")
    threading.Thread(target=reader, daemon=True).start(); threading.Thread(target=translator, daemon=True).start()
    warm.wait(240); emit("ready")
    every = PARTIAL_EVERY; buf, base, sid, speaking, last, lang, seen, checked = np.zeros(0, "float32"), 0, 1, False, 0.0, None, "", -1   # base: stream index of buf[0]
    def close(cut, text=None, l=None):
        """Ends a sentence at sample `cut` of the buffer. What follows stays and starts the next one."""
        nonlocal buf, base, sid, speaking, lang, seen, checked, clipped
        cut = int(cut)
        if text is None: text, l, _ = asr(buf[:cut], lang)
        if (clipped or muted(buf[max(cut - 10 * F, 0):cut])) and (cut < 1.5 * SR or sure < 0.8): text = ""      # a scrap of a word reads as nonsense in a random language
        clipped = False
        if text: emit("final", id=sid, text=text, lang=l, end=base + cut); jobs.put((sid, text, l, base + cut)); sid += 1
        else: emit("partial", id=sid, text="")
        buf, base, speaking, lang, seen, checked = buf[cut:], base + cut, False, None, "", -1
    def split(n, marks, l):
        """Closes everything up to the last word that ends with one of `marks` and has more speech after it."""
        _, l, w = asr(buf[:n], l, words=True)
        k = max((i for i in range(len(w) - 1) if w[i][0].strip()[-1:] in marks and w[i+1][1] <= n / SR), default=None)
        if k is None or not (t := "".join(x[0] for x in w[:k+1]).strip()): return False
        close(min((w[k][2] + w[k+1][1]) / 2 * SR, n - F), t, l); return True
    done = False
    while not done:
        got = [audio.get()]
        while not audio.empty() and len(got) < 400: got.append(audio.get())
        if any(g is None for g in got): done = True; got = [g for g in got if g is not None]
        if got: buf = np.concatenate([buf, *got])
        if len(buf) < F * 4: continue
        n = len(buf) // F * F; tail = min(n, F * 420)      # look at up to the last 13 s
        p = np.asarray(vad(buf[n-tail:n])).reshape(-1); on = p > 0.5; off = n - tail
        if not speaking:
            if on.sum() >= 3: speaking = True; last = time.time(); o = off + int(np.argmax(on)) * F; clipped = muted(buf[max(o - 8 * F, 0):o + F]); k = max(o - 10 * F, off); buf, base = buf[k:], base + k
            elif len(buf) > SR: base += len(buf) - SR // 2; buf = buf[-SR // 2:]     # keep a short lead-in
            continue
        idx = np.flatnonzero(p > 0.35); quiet = len(p) - 1 - (idx[-1] if len(idx) else -1); stop = min(n, max(n - (quiet - 6) * F, F))
        if done or quiet * F / SR >= HANG_SILENCE: close(stop)
        elif quiet * F / SR >= END_SILENCE and checked != base + stop:
            checked = base + stop; text, l, _ = asr(buf[:stop], lang)       # looked at once per pause
            if not text or text[-1] in ENDS: close(stop, text, l)
        elif n / SR >= MAX_LEN:
            if not split(n, ENDS + COMMAS, lang): close(off + (len(p) - 60 + int(np.argmin(p[-60:-6]))) * F)
        elif time.time() - last >= every and quiet * F / SR < END_SILENCE:
            t0 = time.time(); text, lang, _ = asr(buf[:n], lang); last = time.time(); every = max(PARTIAL_EVERY, 2 * (last - t0))     # a slow chip looks less often
            # A sentence already ended and the speaker went on: translate it now instead of waiting for a pause.
            if (cut := SENTENCE.search(text)) and len(text) - cut.end() >= TAIL.get(lang, 12) and split(n, ENDS, lang): speaking = True; continue
            emit("partial", id=sid, text=text)
    jobs.put(None)
    for t in threading.enumerate():
        if t is not threading.current_thread() and t._target is translator: t.join(30)
    try: ask(dict(model=MT, messages=[], keep_alive=0), 5, tries=1)  # give the VRAM back
    except Exception: pass
code = 0
try: main()
except Exception as e: emit("error", text=str(e)); code = 1
if MAC and PACKED: [p.terminate() for p in mine]      # Windows ends it together with the app
sys.stdout.flush(); os._exit(code)  # the reader thread may still be blocked on stdin
