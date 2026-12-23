"""Does int8 damage the voice? Speak Vietnamese with both versions, transcribe with Whisper, compare to the text."""
import os, re, sys, unicodedata
os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np, torch
from scipy.signal import resample_poly
from vieneu.v3turbo import V3TurboVieNeuTTS as C
from faster_whisper import WhisperModel
T = ["Bộ lập lịch chuyển luồng đang rảnh sang nhân khác để giảm độ trễ.", "Nhà đầu tư cho rằng công ty sẽ cắt giảm chi phí sau quý vừa rồi.",
     "Bạn nên kiểm tra dữ liệu đầu vào trước khi gửi truy vấn.", "Card đồ họa mới tiêu thụ ít điện hơn nhưng chạy nhanh gần gấp đôi.",
     "Nếu phiên đăng nhập hết hạn thì phải bắt đầu lại từ đầu.", "Lợi suất trái phiếu giảm mạnh vì lạm phát đã được kiểm soát.",
     "Nhiều người nghĩ rằng thời tiết ngày mai sẽ đẹp hơn hôm nay.", "Chúng ta cần sửa lỗi này trước khi phát hành phiên bản tiếp theo."]
w = WhisperModel("deepdml/faster-whisper-large-v3-turbo-ct2", device="cuda", compute_type="float16")
norm = lambda s: re.sub(r"[^\w ]", " ", unicodedata.normalize("NFC", s).lower()).split()
def edits(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        q, d[0] = d[0], i
        for j, y in enumerate(b, 1): q, d[j] = d[j], min(d[j] + 1, d[j-1] + 1, q + (x != y))
    return d[-1]
import soundfile as sf
# tts_roundtrip.py [fp32,int8 [voice,voice,...]] also writes one sample per voice to m0/out/voices
PR = sys.argv[1].split(",") if len(sys.argv) > 1 else ["fp32", "int8"]
VO = sys.argv[2].split(",") if len(sys.argv) > 2 else ["Trúc Ly", "Anh Khôi"]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "voices")
for pr in PR:
    m = C(backend="onnx", device="cpu", precision=pr)
    for v in VO:
        e = n = 0; al = []
        for t in T:
            a = np.asarray(m.infer(t, voice=v, apply_watermark=False), dtype="float32").reshape(-1); al += [a, np.zeros(16800, "float32")]
            s = "".join(q.text for q in w.transcribe(resample_poly(a, 1, 3).astype("float32"), language="vi", beam_size=1)[0])
            k = edits(norm(t), norm(s)); e += k; n += len(norm(t))
            if k: print(f"   {pr} {v}: {t} -> {s.strip()}")
        print(f"{pr} {v}: word error {100*e/n:.1f}%, {n / (sum(map(len, al)) / 48000 - 0.35*len(T)) * 60:.0f} words/min", flush=True)
        sf.write(os.path.join(OUT, f"mien-nam_{pr}_{v}.wav".replace(" ", "_")), np.concatenate(al[:6]), 48000)
