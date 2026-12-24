"""Speech worker: 16 kHz mono float32 PCM on stdin, one JSON event per line on stdout.

  ready                                     models are loaded
  partial {id, text}                        words so far, still changing
  final   {id, text, lang, end}             clause closed; `end` is the stream sample where speech stopped
  vi      {id, text, end, ms, lang, spk, gender}    translation of a final; lang is not "vi" when answering through the microphone;
                                            ideas are phrases in it that matter.
                                            spk numbers the person who said it, gender is "male", "female" or null, sure when it is certain
A final is one clause: a sentence is cut at its commas while it is still being spoken, and where another person takes over.
  skip    {id, lang}                        the language is not in mt.ALLOWED: nothing is translated or read out
  error   {text}
Runs as its own process so that a crash here never takes the app down; the app restarts it.
"""
import json, os, queue, re, sys, threading, time, zlib
os.environ.setdefault("HF_HUB_OFFLINE", "1")
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mt
from mt import ALLOWED, MAC, NAMES, PACKED, ROOT
if MAC: pass
elif os.path.isdir(CUDA := os.path.join(ROOT, "cuda")):       # packaged copy
    import ctypes, glob
    os.add_dll_directory(CUDA); os.environ["PATH"] = CUDA + os.pathsep + os.environ.get("PATH", "")
    for f in sorted(glob.glob(os.path.join(CUDA, "*.dll"))): ctypes.WinDLL(f)
else: import torch  # noqa: F401  puts the CUDA libraries on the DLL path
from faster_whisper import WhisperModel
from subtitle import cues
from clause import COMMAS, ENDS, cut_at, join, same_start
from faster_whisper.vad import get_vad_model

SR, F = 16000, 512
END_SILENCE = 0.35      # quiet that closes a finished clause
HANG_SILENCE = 0.75     # quiet that closes one that sounds unfinished, so that thoughts are not cut in half
MAX_LEN = 9.0           # speech with no mark at all is cut at a comma, or at its quietest moment
PARTIAL_EVERY = 0.25
DUMP = os.environ.get("KD_DUMP")      # tests: a file for the sound as it came in, and every cut in the log
NEW_PEOPLE = 90.0       # after this much quiet the speakers are counted anew
GGML = os.environ.get("KD_GGML", os.path.join(ROOT, "models", "ggml-large-v3-turbo-q5_0.bin"))      # the same model, for the Mac
SYS = ("Bạn là phiên dịch viên phụ đề. Dịch lời nói người dùng đưa sang tiếng Việt tự nhiên, ngắn gọn, đúng nghĩa. Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch, không giải thích."
       " Người nói vẫn đang nói: đầu vào có thể là một vế câu. Chỉ dịch đúng vế đó để nối tiếp vế trước, không tự thêm ý, không lặp lại.")
MARK = " Đặt ** ở hai đầu cụm từ mang ý chính của vế, dài 2 đến 5 từ, ngay tại chỗ trong bản dịch. Vế không có ý nào đáng nhấn thì không đánh dấu."      # only for the big translator
REPLY = ("Bạn là phiên dịch viên. Dịch câu tiếng Việt người dùng đưa sang {} tự nhiên, lịch sự, đúng nghĩa. "
         "Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch, không giải thích, không phiên âm.")
def settings():
    """Written by the app whenever the source or the reply language changes."""
    try: return json.load(open(os.environ["KD_LIVE"], encoding="utf-8"))
    except Exception: return {}
out_lock = threading.Lock()
def emit(t, **k):
    with out_lock: sys.stdout.write(json.dumps(dict(t=t, **k), ensure_ascii=False) + "\n"); sys.stdout.flush()

audio, heard = queue.Queue(), queue.Queue()
def reader():
    while True:
        b = sys.stdin.buffer.read(F * 4)
        if len(b) < F * 4: audio.put(None); heard.put(None); return
        x = np.frombuffer(b, "<f4"); audio.put(x)
        if DUMP: open(DUMP, "ab").write(b)
        if people.d: heard.put(x)

class People:
    """Tells who is speaking. Runs beside recognition, so it never delays it; without its model everybody has the same voice."""
    def __init__(self): self.d = self.p = None
    def load(self):
        try: import diar; self.d = diar.Diarizer(os.path.join(ROOT, "models", "diar")); self.p = diar.People(self.d)
        except Exception as e: print("speakers:", e, file=sys.stderr)
    def run(self):
        quiet = 0; told = False
        while (x := heard.get()) is not None:
            xs = [x]
            while not heard.empty() and len(xs) < 40:
                if (x := heard.get()) is None: return
                xs.append(x)
            late = heard.qsize() * F / SR
            if late > 10 and not told: told = True; print("speakers: behind, a stretch is left out", file=sys.stderr, flush=True)      # the computer is busy; it goes on afterwards
            x = np.concatenate(xs); quiet = quiet + len(x) if np.abs(x).max() < 1e-3 else 0
            self.d.push(x, late)
            if quiet > NEW_PEOPLE * SR and self.p.all: self.p.anew()
    def turns(self, a, b):
        d = self.d; return d.turns(a, b, 0.6) if d else []
    def who(self, a, b):
        """Number of the person, their gender, and whether that is certain."""
        d = self.d
        if not d: return 0, None, False
        for _ in range(10):         # most of the clause has to be looked at; on a busy computer that can take a moment
            if d.next * 1280 >= a + 0.7 * (b - a): break
            time.sleep(0.05)
        return self.p.who(a, b)
people = People()

jobs, warm = queue.Queue(), threading.Event()
def translator():
    past, foreign, took, recent = [], "en", [], []   # foreign: last foreign language, the one to answer in; recent: the last foreign languages heard
    # Load now and translate a few made-up sentences, short and long, with history: on a computer that never ran the model the graphics
    # driver prepares each part at its first use, which can take a minute, and that must not hit the first real sentence.
    try:
        mt.load(MT); old = []
        for a in ("Good morning.", "The company said its new factory will open next spring and employ about two thousand people from the area.", "He never called back, but we waited all evening anyway.") if PACKED else ("Good morning.",): old.append((a, mt.ask(MT, SYS, a, old, timeout=240)))
    except Exception as e: emit("error", text=f"Chưa mở được model dịch: {e}")
    warm.set()
    while (j := jobs.get()) is not None:
        i, text, lang, start, end, going_on = j; t0 = time.time(); live = settings(); to = "vi"; ideas = []
        if lang not in ALLOWED: emit("skip", id=i, lang=lang); continue      # outside the list: no translation, no voice, no subtitle
        if lang != "vi": foreign = lang if lang in NAMES else foreign
        reply = live.get("reply", "auto")
        if live.get("mic"):      # two-way: Vietnamese goes to the reply language (auto: the last foreign one), foreign comes back in Vietnamese
            to = ("vi" if lang != "vi" else (foreign if reply == "auto" else reply))
        else:                    # listening: everything goes to the chosen language; auto keeps Vietnamese
            to = "vi" if reply == "auto" else reply
            if lang != "vi":
                # Two foreign languages in the last few clauses: two people speaking to each other. Each is translated into the other, and Vietnamese only stands by.
                recent[:] = (recent + [lang])[-8:]; pair = sorted(set(recent))
                # Only with the reply on auto: a chosen reply language is kept for every clause, so Vietnamese is never sent to another language.
                if live.get("pair", True) and len(pair) == 2 and lang in pair and reply == "auto": to = pair[1] if lang == pair[0] else pair[0]
        if to == lang: emit("vi", id=i, text=text, cues=cues(text), end=end, ms=0, lang=lang, same=True); continue      # already in that language: the original stays, nothing is translated or read again
        try:
            if to == "vi":
                mark = live.get("ideas", True) and "index" not in MT; old = past if mark else [(a, b.replace("**", "")) for a, b in past]      # it goes on the way it began
                marked = mt.ask(MT, SYS + (MARK if mark else ""), text, old, terms=mt.terms_in(text)); clean, at = mt.ideas(marked); vi = join(clean, text, going_on); ideas = [clean[a:b] for a, b in at]
            else: vi = mt.ask(MT, REPLY.format(NAMES[to]), text, to=to)
        except Exception as e: emit("error", text=f"Không dịch được: {e}"); continue
        ms = round((time.time() - t0) * 1000)
        if to == "vi": past.append((text, marked)); del past[:-3]
        took.append(ms); spk, gender, sure = people.who(start, end)
        if len(took) == 12 and sorted(took)[6] > 900 and MT == mt.BIG: mt.too_slow()      # the next start takes the small one
        emit("vi", id=i, text=vi, cues=cues(vi) if vi else [], end=end, ms=ms, lang=to, ideas=ideas, spk=spk, gender=gender, sure=sure)

GHOST = {"you", "thank you", "thanks for watching", "thank you for watching", "bye", "ご視聴ありがとうございました", "谢谢观看", "시청해주셔서 감사합니다"}
def muted(x):
    """What the app sends while its own voice is playing in microphone mode. Computer sound can fade to values just as small by itself."""
    return bool(((x != 0) & (np.abs(x) < 1e-11)).any()) and bool(settings().get("mic"))
def is_ghost(text, no_speech):
    """Whisper invents these over music and noise. Real ones are kept when it is sure that someone spoke."""
    t = text.lower().strip(" .!?。！,")
    if not any(c.isalnum() for c in t): return True
    return t == "you" or (t in GHOST and no_speech > 0.1)

def main():
    global MT
    if DUMP: open(DUMP, "wb").close()
    pick = mt.choose(); MT = pick["mt"]; print("models:", pick, file=sys.stderr, flush=True)
    sure, clipped = 1.0, False      # how certain the language is; whether the start of the sentence was lost to our own voice
    vad = get_vad_model()
    if MAC: from whisper_mac import Mac; m = Mac(GGML)
    else: m = WhisperModel(pick["asr"], device=pick["device"], compute_type=os.environ.get("KD_ASR_TYPE", "int8" if pick["device"] == "cpu" else "int8_float16"))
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
    asr(np.zeros(SR, "float32"), "en"); people.load()
    if people.d: threading.Thread(target=people.run, daemon=True).start()
    threading.Thread(target=reader, daemon=True).start(); threading.Thread(target=translator, daemon=True).start()
    warm.wait(240); emit("ready")
    every = PARTIAL_EVERY; buf, base, sid, speaking, last, lang, checked, looked, before, going_on = np.zeros(0, "float32"), 0, 1, False, 0.0, None, -1, -1, "", False   # base: stream index of buf[0]
    def close(cut, text=None, l=None, more=False):
        """Ends a clause at sample `cut` of the buffer. What follows stays and starts the next one; `more`: the speaker has already gone on."""
        nonlocal buf, base, sid, speaking, lang, checked, clipped, before, going_on
        cut = int(cut)
        if text is None: text, l, _ = asr(buf[:cut], lang)
        if (clipped or muted(buf[max(cut - 10 * F, 0):cut])) and (cut < 1.5 * SR or sure < 0.8): text = ""      # a scrap of a word reads as nonsense in a random language
        clipped = False
        if text: emit("final", id=sid, text=text, lang=l, end=base + cut); jobs.put((sid, text, l, base, base + cut, going_on)); sid += 1; going_on = more and text[-1] not in ENDS
        else: emit("partial", id=sid, text="")
        if DUMP: print(f"close {base/SR:.2f}..{(base+cut)/SR:.2f} more={more} {text!r} turns={people.turns(base, base+cut)}", file=sys.stderr, flush=True)
        buf, base, speaking, checked, before = buf[cut:], base + cut, more, -1, ""
        if not more: lang = None; going_on = False
    def split(n, l, w, k):
        """Closes everything up to word `k` of the words heard so far."""
        if k is None or k + 1 >= len(w) or w[k+1][1] > n / SR or not (t := "".join(x[0] for x in w[:k+1]).strip()): return False
        close(max(F, min((w[k][2] + w[k+1][1]) / 2 * SR, n - F)), t, l, True); return True
    def last_mark(w): return max((i for i in range(len(w) - 1) if w[i][0].strip()[-1:] in ENDS + COMMAS), default=None)
    def takeover(n):
        """Another person has begun: what the first one said is closed there."""
        t = people.turns(base, base + n)
        if len(t) < 2 or not F * 12 < (cut := t[1][1] - base) < n - F * 4: return False
        close(cut, more=True); return True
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
        if done or quiet * F / SR >= HANG_SILENCE:
            while takeover(stop): stop = min(stop, len(buf) // F * F)
            close(min(stop, len(buf)))
        elif quiet * F / SR >= END_SILENCE and checked != base + stop:
            if takeover(stop): continue
            checked = base + stop; text, l, _ = asr(buf[:stop], lang)       # looked at once per pause
            if not text or text[-1] in ENDS + COMMAS: close(stop, text, l)
        elif time.time() - last >= every and quiet * F / SR < END_SILENCE:
            if takeover(n): continue
            t0 = time.time(); text, lang, w = asr(buf[:n], lang, words=True); last = time.time(); every = max(PARTIAL_EVERY, 1.2 * (last - t0))     # a slow chip looks less often
            # Whisper sometimes leaves out the first words when it is asked for times. Speech before the first word it gives is looked at by itself.
            if w and w[0][1] > 0.8 and looked != base:
                looked = base; k = int(w[0][1] * SR) // F
                if off == 0 and (p[:k] > 0.5).sum() >= 10:
                    t, l, _ = asr(buf[:k * F], lang)
                    if t: close(k * F, t, l, True); continue
            # The clause must have been heard the same way twice, or be well behind what is being said now.
            k = cut_at([x[0] for x in w], lang)
            if k is not None and ((before and same_start("".join(x[0] for x in w[:k+1]), before)) or len(w) - k > 3) and split(n, lang, w, k): continue
            before = text; emit("partial", id=sid, text=text)
            if n / SR >= MAX_LEN and not split(n, lang, w, last_mark(w)): close(off + (len(p) - 60 + int(np.argmin(p[-60:-6]))) * F, more=True)
    jobs.put(None)
    for t in threading.enumerate():
        if t is not threading.current_thread() and t._target is translator: t.join(30)
    if not settings().get("reading"): mt.unload(MT)       # give the VRAM back, unless the reading mode is using it
code = 0
try: main()
except Exception as e:
    code = 1
    try: emit("error", text=str(e))
    except OSError: pass        # the app itself is gone, so nobody reads this any more
if MAC and PACKED: [p.terminate() for p in mt.mine]      # Windows ends it together with the app
try: sys.stdout.flush()
except OSError: pass
os._exit(code)  # the reader thread may still be blocked on stdin
