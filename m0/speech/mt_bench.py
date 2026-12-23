"""Local translation models through Ollama: time to first token, total time, and the output to read."""
import json, sys, time, urllib.request
T = ["The scheduler moves idle threads to another core, which reduces latency but increases cache misses.",
     "Bond yields fell sharply because traders now believe inflation is finally under control.",
     "このグラフを見ると、去年の売上が大きく伸びたことがわかります。", "分析师认为，央行可能会在下个月再次降低利率。",
     "오류가 발생하면 설정 파일을 확인한 뒤에 다시 실행해 주세요.", "Yeah, that build was completely broken, so we rolled it back."]
S = "Bạn là phiên dịch viên phụ đề. Dịch câu người dùng đưa sang tiếng Việt tự nhiên, ngắn gọn, đúng nghĩa. Giữ nguyên tên riêng, mã lệnh và tên sản phẩm. Chỉ trả về bản dịch."
def go(m, t):
    b = dict(model=m, stream=True, keep_alive="60s", think=False, options=dict(temperature=0, num_predict=160, num_ctx=2048), messages=[dict(role="system", content=S), dict(role="user", content=t)])
    r = urllib.request.Request("http://127.0.0.1:11434/api/chat", json.dumps(b).encode(), {"Content-Type": "application/json"}); t0 = time.time(); f = None; o = ""
    try:
        for l in urllib.request.urlopen(r, timeout=60):
            c = json.loads(l).get("message", {}).get("content", "")
            if c and f is None: f = time.time() - t0
            o += c
    except urllib.error.HTTPError as e: return 0, 0, "HTTP " + e.read().decode()[:100]
    return f or 0, time.time() - t0, o.strip()
for m in sys.argv[1:]:
    go(m, "Hello."); print("==", m)
    for t in T: f, a, o = go(m, t); print(f"{f*1000:4.0f}/{a*1000:4.0f} ms  {o}", flush=True)
