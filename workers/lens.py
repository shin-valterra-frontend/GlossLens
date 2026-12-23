"""Reading worker: translates the blocks of text found under the glass.

stdin   {"blocks": [{"k": "...", "text": "...", "kind": "title|lead|body|item|cell|caption"}]}     a newer request replaces what is still waiting
stdout  {"t": "ready"}
        {"t": "vi", "k": "...", "text": "...", "ideas": [[from, to]]}       "text" is null when the block is Vietnamese already; ideas are places in it, in letters
        {"t": "skip", "k": "...", "lang": "es"}     source language is not in mt.ALLOWED: the block stays as on the page
        {"t": "error", "text": "..."}
"""
import json, os, queue, re, sys, threading
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mt
VI = set("ăâđêôơưạảấầẩẫậắằẳẵặẹẻẽếềểễệỉĩịọỏốồổỗộớờởỡợụủứừửữựỳỵỷỹ")      # letters that no other language on this list uses, or hardly
SYS = ("Bạn là biên dịch viên báo và sách. Dịch văn bản người dùng đưa sang tiếng Việt tự nhiên, đủ ý, đúng nghĩa. Giữ nguyên tên người và tên thương hiệu. Giữ đúng mọi số liệu; ngày tháng viết theo kiểu Việt, ví dụ March 5, 2024 thành ngày 5 tháng 3 năm 2024. "
       "Văn bản do máy đọc từ màn hình nên có thể sai vài chữ cái, hãy hiểu theo nghĩa đúng. Chỉ trả về bản dịch, không giải thích.")
MARK = (" Trong bản dịch, đặt ** ở hai đầu một cụm nói lên ý chính của đoạn, dài 2 đến 6 từ, không phải con số hay tên riêng. Đánh dấu ngay tại chỗ trong câu, không chép lại cụm đó. Không quá 1 cụm mỗi đoạn; đoạn không có ý chính thì không đánh dấu.")
KIND = dict(title=" Đây là tiêu đề: dịch gọn như tiêu đề báo Việt, không thêm dấu chấm cuối.", cell=" Đây là một ô trong bảng: dịch thật ngắn, giữ nguyên số.", item=" Đây là một mục trong danh sách: giữ nguyên ký hiệu đầu dòng.", caption=" Đây là chú thích ảnh.")

def vietnamese(t):
    a = [c for c in t.lower() if c.isalpha()]; return len(a) > 3 and sum(c in VI for c in a) / len(a) > 0.08
def numbers(t): return sorted(re.sub(r"[.,\s]", "", n) for n in re.findall(r"\d[\d.,]*", t))
def lost(a, b):
    """Numbers of the original that the translation does not have. English half days and month names may become numbers, so extra ones are fine."""
    have = numbers(b); out = []
    for n in numbers(a):
        if n in have: have.remove(n)
        else: out.append(n)
    return out
def parts(t, most=700):
    """Long paragraphs go sentence by sentence, as many together as fit."""
    out = [""]
    for s in filter(None, re.split(r"(?<=[.!?])\s+|(?<=[。！？])", t)):
        if out[-1] and len(out[-1]) + len(s) > most: out.append("")
        out[-1] = (out[-1] + " " + s).strip()
    return out
TAG = " Dòng đầu tiên chỉ ghi mã ngôn ngữ của văn bản gốc trong ngoặc vuông, ví dụ [en], [ja], [es]. Từ dòng sau là bản dịch."
class Skip(Exception):
    """The block is in a language outside mt.ALLOWED: it stays as it is on the page."""
    def __init__(self, code): super().__init__(code); self.code = code
def code_of(a):
    """Takes the [xx] tag off the front of an answer. Returns (code or None, rest)."""
    m = re.match(r"\s*\[([a-z]{2,3})\]\s*", a)
    return (m[1], a[m.end():]) if m else (None, a)
def translate(model, text, kind):
    if vietnamese(text): return None
    out = []; mark = MARK if kind in ("body", "lead") and "index" not in model and len(text) > 60 else ""
    tag = TAG if "index" not in model else ""      # the index model keeps its fixed instruction and gives no tag
    for n, p in enumerate(parts(text)):
        s = SYS + KIND.get(kind, "") + mark + tag; terms = mt.terms_in(p); a = mt.ask(model, s, p, terms=terms, room=500)
        code, a = code_of(a) if tag else (None, a)
        if n == 0 and code and code not in mt.ALLOWED: raise Skip(code)
        if miss := lost(p, a):
            b = mt.ask(model, s + " Bắt buộc giữ đủ các số: " + ", ".join(miss) + ".", p, terms=terms, room=500)
            b = code_of(b)[1] if tag else b
            if len(lost(p, b)) < len(miss): a = b
        out.append(a)
    r = " ".join(out); return r.rstrip(".") if kind == "title" and not text.rstrip().endswith(".") else r

def main():
    wants, emit = queue.Queue(), lambda **k: (sys.stdout.write(json.dumps(k, ensure_ascii=False) + "\n"), sys.stdout.flush())
    def reader():
        for l in sys.stdin.buffer:
            try: wants.put(json.loads(l))
            except ValueError: pass
        wants.put(None)
    threading.Thread(target=reader, daemon=True).start(); model = mt.choose()["mt"]
    try: mt.load(model)
    except Exception as e: emit(t="error", text=f"Chưa mở được model dịch: {e}")
    emit(t="ready"); todo = []
    while True:
        while not wants.empty() or not todo:
            if (w := wants.get()) is None:
                try: reading = json.load(open(os.environ["KD_LIVE"], encoding="utf-8")).get("reading")
                except Exception: reading = False
                if reading: mt.unload(model)       # the app closed while reading: give the graphics memory back
                return
            todo = w["blocks"][:]
        b = todo.pop(0)
        try:
            r = translate(model, b["text"], b["kind"]); clean, at = mt.ideas(r) if r else (None, []); emit(t="vi", k=b["k"], text=clean, ideas=at)
        except Skip as e: emit(t="skip", k=b["k"], lang=e.code)
        except Exception as e: emit(t="error", text=f"Không dịch được: {e}")
if __name__ == "__main__":
    if "--test" in sys.argv:
        assert vietnamese("Các nhà nghiên cứu vừa công bố") and not vietnamese("The café résumé was déjà vu") and lost("in 1998 it cost 1,200", "năm 1998 giá 1.200") == [] and lost("5 of 7", "5 trên bảy") == ["7"]
        assert len(parts("A b c. " * 300)) == 3 and " ".join(parts("One. Two? 0.5 three")) == "One. Two? 0.5 three"
        assert mt.ideas("Họ **chưa có nơi sạc** xe.") == ("Họ chưa có nơi sạc xe.", [[3, 18]]) and mt.ideas("Anh ấy bước về phía dòng sông. **Bước về phía dòng sông**") == ("Anh ấy bước về phía dòng sông.", []) and mt.ideas("a ** b") == ("a  b", [])
        m = mt.choose()["mt"]; import time
        for k, t in [("title", "AI Revolutionizes Real-Time Translation Across Global Media"), ("body", "Researchers at Stanford announced on March 14, 2025 that the new system, which costs about $1,200, helps readers understand any page in less than 0.5 seconds."), ("cell", "Range (miles)"), ("caption", "Photo: Maria Lopez / Reuters"), ("item", "• Restart the game after you change the language")]:
            t0 = time.time(); r = translate(m, t, k); print(f"{(time.time()-t0)*1000:4.0f}ms {k:8} {r}"); assert not lost(t, r) or k == "title"
        print("ok")
    else: main()
