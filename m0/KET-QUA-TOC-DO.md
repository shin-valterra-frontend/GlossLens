# Tốc độ dịch từng vế và đa giọng

Đo ngày 23/12/2026 trên RTX 5060 Ti 16 GB và i5-14400F. Hội thoại mẫu tiếng Anh 49 giây, ba người (một nữ, hai nam), giọng máy, nói liền không nghỉ. Chưa đo với giọng người thật.

## Trong app thật, cùng một đoạn âm thanh

| | Bản cũ, cả câu | Bản mới, từng vế |
| --- | --- | --- |
| Một lời nói chờ chữ dịch, trung bình | 5,4 giây | 2,6 giây |
| Một lời nói chờ giọng Việt, trung bình (phần được đọc) | 6,4 giây | 3,9 giây |
| Bị bỏ giọng vì quá trễ | 5 trên 11 câu | 1 trên 22 vế |
| Giọng đọc | một giọng cho cả ba | ba giọng, đúng người ở mọi vế |

Chạy lại: `python m0/e2e.py THU_MUC m0/out/talk/talk3.wav > a.txt`, rồi `python m0/e2e_sum.py a.txt`. Đoạn mẫu tạo bằng `m0/speech/make_talk.py`.

## Model dịch, từng vế (18 vế Anh, Nhật, Trung, Hàn)

| Model | Trung vị mỗi vế | Nhận xét khi đọc bản dịch |
| --- | --- | --- |
| Hy-MT3 1.8B Q4 | 117 ms | Sai vài thuật ngữ ("memory leak" thành tràn bộ nhớ) |
| Index-Translate 2B Q4 | 119 ms | Đúng nghĩa, nối vế kém hơn một chút |
| Gemma 4 12B | 227 ms | Nối vế tự nhiên nhất |

Chọn: Gemma 4 12B cho card từ 11 GB, Index-Translate 2B cho card nhỏ hơn. Với Index-Translate, một lời nói chờ chữ dịch 2,2 giây, so với 2,5 giây của Gemma trong cùng bài thử. Nhận xét chất lượng dựa trên 7 câu, chưa phải phép đo.

## Người nói

`m0/speech/diar_test.py`: đúng 36 trên 36 lượt ở năm hội thoại ghép từ giọng máy, kể cả nam với nam và nữ với nữ. Dùng khoảng 30% thời gian thực trên 4 luồng CPU. Một giọng nam rất cao (Quang Sơn, 172 Hz) bị đoán là nữ.

## Giọng bổ sung

`m0/speech/voice_survey.py` đo cả 25 giọng có sẵn. Độ tuổi không có trong dữ liệu của VieNeu, phần sắc thái dưới đây suy từ cao độ và kiểu đọc.

| Giọng | Giới | Miền | Sắc thái | Cao độ | Từ mỗi phút | Lỗi khi nghe lại (54 từ) |
| --- | --- | --- | --- | --- | --- | --- |
| Thái Sơn | Nam | Nam | ấm, kể chuyện | 126 Hz | 229 | 2 |
| Quang Sơn | Nam | Trung | sáng, trẻ | 162 Hz | 211 | 3 |
| Minh Đức | Nam | Bắc | chững, tin tức | 155 Hz | 220 | 0 |
| Thùy Dung | Nữ | Nam | rõ, tin tức | 225 Hz | 279 | 0 |
| Ngọc Trân | Nữ | Trung | trầm, chín chắn | 195 Hz | 217 | 2 |
| Mai Anh | Nữ | Bắc | rõ, tin tức | 216 Hz | 241 | 0 |
| Đoan Trang | Nữ | Bắc | cao, trẻ | 254 Hz | 234 | 0 |

## Đang đọc

Trang báo mẫu `m0/read/article.html`: nhận chữ 15 khối mất 116 đến 176 ms. Khi model đã nằm trong bộ nhớ, tiêu đề ra sau 0,3 giây, cả trang sau 5,2 giây. Mở lần đầu chờ nạp model khoảng 7 giây. Cuộn lại chỗ cũ không phải dịch lại. Chạy lại: `python m0/test_read.py THU_MUC`.
