"""Turns a Vietnamese translation into subtitle cues that read well.

A line should hold one thought. Lines break after punctuation first, then before a word that opens a new thought
(nhưng, vì, để, khi...), and never right after a word that needs what follows it (của, là, một, đã...).
A cue is one or two lines; longer sentences become several cues shown one after another.
"""
import re
MAX = 48          # characters that fit one line at the default size
OPEN = {"nhưng", "vì", "nên", "để", "khi", "nếu", "mà", "và", "rồi", "hoặc", "hay", "thì", "do", "bởi", "sau", "trước", "trong", "với", "bằng", "từ", "tại",
        "cho", "đến", "ở", "như", "dù", "tuy", "cũng", "còn", "giúp", "khiến", "rằng", "nhờ", "theo", "về", "chứ", "cùng"}
LEAN = {"của", "là", "một", "những", "các", "mỗi", "mọi", "đã", "đang", "sẽ", "không", "chưa", "rất", "quá", "khá", "bị", "được", "phải", "cần", "có", "có thể", "hãy", "đừng",
        "này", "hơn", "nhất", "thêm", "lại", "vẫn", "chỉ", "ngay", "cái", "con", "chiếc", "sự", "việc", "người", "tôi", "bạn", "anh", "chị", "cô", "ông", "bà", "họ", "chúng", "ta", "nó"} | OPEN
LEAN -= {"này", "hơn", "nhất", "lại", "ta", "nó"}

TIED = {"tiếp", "mới", "cũ", "này", "đó", "ấy", "kia", "khác", "lớn", "nhỏ", "chính", "nhất", "hơn", "riêng", "chung", "gốc", "cao", "thấp"}
PAIR = {"tiếp theo", "kèm theo", "trở về", "trở lại", "bên trong", "bên cạnh", "tuy nhiên", "ngoài ra", "đầu tiên", "cuối cùng", "bao gồm", "đối với", "bởi vì", "cho nên", "trong khi", "sau khi", "trước khi", "để cho", "cùng với", "so với", "nhờ vào", "dựa vào", "dựa trên", "đến khi", "cho đến", "cho rằng", "nói rằng", "mặc dù", "ngay khi", "như thế", "như vậy", "không thể", "vì vậy", "vì thế"}

PAIR |= set("""phiên bản|thư viện|bộ nhớ|dữ liệu|công ty|thị trường|lãi suất|ngân hàng|doanh thu|chi phí|lợi nhuận|kinh tế|công nghệ|khoa học|nghiên cứu|bệnh nhân|điều trị|phương pháp|triệu chứng|phát triển|phát hành|phát hiện|khởi động|khởi hành|cài đặt|ngôn ngữ|trò chơi|người dùng|người chơi|khách hàng|sản phẩm|dịch vụ|hệ thống|chương trình|phần mềm|phần cứng|máy tính|điện thoại|mạng lưới|thông tin|vấn đề|giải pháp|kết quả|nguyên nhân|thời gian|không gian|thế giới|quốc gia|chính phủ|chính sách|xã hội|lịch sử|tương lai|hiện tại|quá khứ|hôm nay|hôm qua|ngày mai|bây giờ|nhân viên|đội ngũ|dự án|kế hoạch|mục tiêu|chiến lược|đầu tư|cổ phiếu|trái phiếu|lạm phát|hiệu suất|tốc độ|chất lượng|số lượng|khả năng|cơ hội|kinh nghiệm|kiến thức|học sinh|sinh viên|giáo dục|sức khỏe|năng lượng|môi trường|thời tiết|âm nhạc|bộ phim|hình ảnh|âm thanh|câu chuyện|ý tưởng|quan trọng|cần thiết|đơn giản|phức tạp|hiệu quả|nhanh chóng|dễ dàng|khó khăn|đặc biệt|thực sự|hoàn toàn|gần đây|thay đổi|cải thiện|sử dụng|kiểm tra|kiểm soát|bắt đầu|kết thúc|tiếp tục|giải thích|tăng trưởng|cắt giảm|mô hình|trí tuệ|nhân tạo|mã nguồn|tính năng|giao diện|máy chủ|đám mây|bảo mật|tài khoản|trung ương|nhà đầu|ví dụ|mọi người|chúng ta|chúng tôi|bất kỳ|tất cả|hầu hết|ít nhất|nhiều hơn|sân bay|nhà ga|đồng nghiệp|gia đình|bạn bè""".split("|"))

def _cost(words, i):
    """How bad it is to break the line between words[i-1] and words[i]."""
    a, b = words[i-1], words[i]
    if a[-1] in ".?!…:;": return 0
    if a[-1] in ",–—": return 4
    x, y = a.lower().strip("\"'()“”"), b.lower().strip("\"'()“”")
    if f"{x} {y}" in PAIR: return 120
    if y in OPEN and x not in LEAN: return 12
    c = 60 if x in LEAN else 34
    if y in TIED: c += 40                                  # describes the word before it
    if a[:1].isupper() and b[:1].isupper(): c += 50        # inside a name
    if re.search(r"\d", a): c += 40                        # number and its unit
    return c

def _lines(text):
    w = text.split(); n = len(w)
    if not w: return []
    best = [0.0] + [1e18] * n; cut = [0] * (n + 1)
    for j in range(1, n + 1):
        size = -1
        for i in range(j - 1, -1, -1):
            size += len(w[i]) + 1
            if size > MAX and i < j - 1: break
            c = best[i] + (0 if i == 0 else _cost(w, i)) + 3 + max(0, 16 - size) ** 2 * 0.25   # very short lines are jumpy
            if c < best[j]: best[j], cut[j] = c, i
    out, j = [], n
    while j: out.append(" ".join(w[cut[j]:j])); j = cut[j]
    return out[::-1]

def _group(ls):
    """Pairs lines into cues so that the screen changes at the strongest pauses."""
    n = len(ls); best, cut = [0.0] + [1e18] * n, [0] * (n + 1)
    for j in range(1, n + 1):
        for i in (j - 1, j - 2):
            if i < 0: continue
            pause = 0 if i == 0 else _cost(ls[i-1].split()[-1:] + ls[i].split()[:1], 1)
            c = best[i] + 9 + pause * 0.6
            if c < best[j]: best[j], cut[j] = c, i
    out, j = [], n
    while j: out.append(ls[cut[j]:j]); j = cut[j]
    return out[::-1]

def cues(text):
    """Text -> list of cues, each one or two lines joined with a newline."""
    out = []
    # A new sentence starts a new cue unless both sentences are short enough to share one.
    sentences = [s for s in re.split(r"(?<=[.?!…])\s+", re.sub(r"\s+", " ", text).strip()) if s]
    for s in sentences:
        ls = _lines(s)
        for k, c in enumerate(_group(ls)):
            if k == 0 and len(ls) == 1 and out and "\n" not in out[-1] and len(out[-1]) + len(c[0]) < 70 and out[-1][-1] in ".?!…": out[-1] += "\n" + c[0]
            else: out.append("\n".join(c))
    # A leftover of one or two words does not deserve its own screen.
    if len(out) > 1 and len(out[-1]) < 12 and out[-2].count("\n") == 0: out[-2:] = [out[-2] + "\n" + out[-1]]
    return out

if __name__ == "__main__":
    T = ["Chúng ta cần khắc phục lỗi rò rỉ bộ nhớ, trước khi phát hành phiên bản tiếp theo của thư viện.",
         "Nếu bạn mở menu cài đặt, bạn có thể thay đổi ngôn ngữ mà không cần khởi động lại trò chơi.",
         "Bộ lập lịch chuyển các luồng rảnh sang lõi khác, giúp giảm độ trễ nhưng làm tăng lỗi bộ nhớ đệm.",
         "Nhảy xuống từ đỉnh núi đối với anh chàng này chỉ là chuyện nhỏ. Xem cách anh ấy lướt đi trong không trung kìa.",
         "Doanh thu của chúng ta tăng 12% trong quý này, chủ yếu nhờ vào doanh số trực tuyến.", "Ừ. Đúng rồi. Đi thôi.",
         "Các nhà phân tích của ngân hàng Goldman Sachs cho rằng Ngân hàng Trung ương có thể sẽ tiếp tục giảm lãi suất vào tháng tới vì lạm phát đã được kiểm soát và thị trường lao động đang yếu đi."]
    for t in T:
        c = cues(t); ls = [l for x in c for l in x.split("\n")]
        assert " ".join(ls) == t, t                                              # nothing lost or changed
        assert all(len(l) <= MAX for l in ls) and all(x.count("\n") <= 1 for x in c), c
        assert not any(l.split()[-1].lower() in LEAN for l in ls), ls             # no line ends hanging
        print("\n--\n".join(c), "\n=====")
    print("ok")
