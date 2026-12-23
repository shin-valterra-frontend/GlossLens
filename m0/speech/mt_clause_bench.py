"""Translation clause by clause, the way the app does it: time to the full clause, and the output to read.
  mt_clause_bench.py model...     (glosslens-hy-mt3, glosslens-index, gemma4:12b)"""
import json, sys, time, urllib.request
import numpy as np
SYS = ("Bạn là phiên dịch viên phụ đề. Dịch câu người dùng đưa sang tiếng Việt tự nhiên, ngắn gọn, đúng nghĩa. Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch, không giải thích."
       " Người nói vẫn đang nói: đầu vào có thể là một vế câu. Chỉ dịch đúng vế đó để nối tiếp vế trước, không tự thêm ý, không lặp lại.")
S = [["The company said on Tuesday that it will close two of its older factories,", "because demand for gasoline cars has fallen much faster than anyone expected,", "but most of the workers will be offered new jobs at the battery plant next door."],
     ["Honestly, I didn't believe her at first,", "but when she showed me the letter,", "I realized that my brother had been lying to all of us for years."],
     ["Yeah, that build was completely broken,", "so we rolled it back,", "and Priya is going to look at the memory leak on Monday."],
     ["He didn't just win the race,", "he broke a record that had stood since 1998."],
     ["このグラフを見ると、", "去年の売上が大きく伸びたものの、", "利益はほとんど変わっていないことがわかります。"],
     ["分析师认为，", "央行可能会在下个月再次降低利率，", "因为通胀已经得到控制。"],
     ["오류가 발생하면", "설정 파일을 확인한 뒤에 다시 실행해 주세요."]]
def ask(m, msgs, **o):
    b = dict(model=m, stream=False, think=False, keep_alive="2m", messages=msgs, options=dict(temperature=0, num_predict=120, num_ctx=2048, **o))
    r = urllib.request.Request("http://127.0.0.1:11434/api/chat", json.dumps(b).encode(), {"Content-Type": "application/json"}); t = time.time()
    return json.load(urllib.request.urlopen(r, timeout=90))["message"]["content"].strip(), (time.time() - t) * 1000
def messages(m, past, text):
    if "hy-mt3" in m: ask_ = lambda t: "Translate the following text into Vietnamese. Note that you should only output the translated result without any additional explanation:\n\n" + t; h = []
    elif "index" in m: ask_ = lambda t: "请将以下文本翻译为越南语，直接输出翻译结果，不要进行任何解释。\n" + t; h = []
    else: ask_ = lambda t: t; h = [dict(role="system", content=SYS)]
    for a, b in past: h += [dict(role="user", content=ask_(a)), dict(role="assistant", content=b)]
    return h + [dict(role="user", content=ask_(text))]
for m in sys.argv[1:]:
    ask(m, messages(m, [], "Hello.")); ms = []; print("=====", m)
    for s in S:
        past = []
        for c in s: o, t = ask(m, messages(m, past[-2:], c)); past.append((c, o)); ms.append(t)
        print("  " + " / ".join(b for _, b in past), flush=True)
    print(f"  clause: median {np.median(ms):.0f} ms, slowest {max(ms):.0f} ms")
