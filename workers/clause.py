"""Where a sentence that is still being spoken can already be cut, so that its first part is translated and read out while the rest is said."""
import re
ENDS, COMMAS = ".?!…。？！", ",;:，、；："
# Words that open a new clause when no comma was heard. Only after enough words, and never as the last thing heard.
OPEN = dict(en={"because", "but", "so", "which", "although", "while", "unless", "whereas", "and", "when", "if", "where", "since", "until", "before", "after"},
            fr={"parce", "mais", "donc", "quand", "et", "alors", "car"}, de={"weil", "aber", "und", "dass", "wenn", "denn", "obwohl"}, es={"porque", "pero", "y", "cuando", "aunque", "entonces"})
CJK = {"ja": (7, 3), "zh": (6, 3), "ko": (8, 3)}        # letters before and after a cut; other languages count words
def size(t, lang): return len(re.sub(r"\W", "", t)) if lang in CJK else len(t.split())

def cut_at(words, lang):
    """Index of the word after which to cut, or None. `words` are the words heard so far, spaces included as Whisper gives them."""
    lo, hi = CJK.get(lang, (4, 2)); best = None
    for i in range(len(words) - 1):
        a, b = words[i].strip(), words[i+1].strip()
        left, right = size("".join(words[:i+1]), lang), size("".join(words[i+1:]), lang)
        if right < hi or not a: continue
        if a[-1] in ENDS and right >= 3 and not re.fullmatch(r"(?:Mr|Mrs|Ms|Dr|St|vs|etc|[A-Z])\.", a): best = i
        elif a[-1] in COMMAS and left >= lo and not (a[-1] == "," and re.search(r"\d,$", a) and b[:1].isdigit()): best = i
        elif lang in OPEN and b.lower().strip(",") in OPEN[lang] and left >= 7 and right >= 3: best = i if best is None or left - size("".join(words[:best+1]), lang) >= 7 else best
    return best

def same_start(a, b):
    """The earlier hearing agrees with this one, apart from marks and capitals."""
    f = lambda t: re.sub(r"[\W_]+", "", t.lower()); return f(b).startswith(f(a))

def join(vi, src, going_on):
    """Capital or small first letter, depending on whether this part continues a sentence. Names stay as they are."""
    if not vi: return vi
    first = re.match(r"\W*(\w+)", vi); first = first[1] if first else ""
    if not going_on: return vi[0].upper() + vi[1:]
    if re.search(rf"(?<!\w){re.escape(first)}(?!\w)", src) or first[1:].lower() != first[1:] or re.match(r"\w+ [A-ZĐÀ-Ỹ]", vi): return vi
    return vi[0].lower() + vi[1:]

if __name__ == "__main__":
    W = lambda t: re.findall(r"\s*\S+", t); C = lambda t, l="en": (lambda w, i: None if i is None else "".join(w[:i+1]).strip())(W(t) if l == "en" else re.findall(r"[^、。]+[、。]?", t), cut_at(W(t) if l == "en" else re.findall(r"[^、。]+[、。]?", t), l))
    for t, want in [("The company said on Tuesday that it will close two factories, because", None), ("The company said on Tuesday that it will close two factories, because demand has", "The company said on Tuesday that it will close two factories,"),
                    ("Well, I think", None), ("It cost 1,200 dollars in", None), ("I asked Dr. Smith about it", None), ("That is fine. We can", None), ("That is fine. We can go", "That is fine."), ("We looked at the numbers for the whole year because the board wanted", "We looked at the numbers for the whole year"), ("salt and pepper and bread are", None)]:
        assert C(t) == want, (t, C(t))
    assert C("このグラフを見ると、去年の売上が", "ja") == "このグラフを見ると、"
    assert same_start("The company said,", "the company said that it") and not same_start("The company sad", "The company said that")
    assert [join("Tôi hiểu", "I see", True), join("Priya sẽ xem", "and Priya will", True), join("nếu có lỗi", "if", False), join("Ngân hàng Trung ương", "the bank", True)] == ["tôi hiểu", "Priya sẽ xem", "Nếu có lỗi", "ngân hàng Trung ương"]
    print("ok")
