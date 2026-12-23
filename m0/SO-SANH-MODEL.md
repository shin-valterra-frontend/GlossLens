# So sánh model cho M1

Đo ngày 23/12/2026, mỗi model chạy một mình trên RTX 5060 Ti và i5-14400F.

## Nhận diện giọng (tạm thời)

10 câu tiếng Anh do máy đọc, thêm một lượt có nhạc to (lời chỉ lớn hơn nhạc 3 dB).

| Model | Lỗi từ, sạch / nhạc to | Thời gian mỗi câu | VRAM |
| --- | --- | --- | --- |
| Whisper small | 1,5% / 1,5% | 113ms | 0,7GB |
| Whisper large-v3-turbo | 1,5% / 1,5% | 184ms | 2,3GB |
| Qwen3-ASR 0.6B | 0,7% / 0,7% | 678ms | 1,7GB |
| Qwen3-ASR 1.7B | 1,5% / 0,7% | 701ms | 4,2GB |

Chênh lệch lỗi ở đây chỉ là một từ trên khoảng 135 từ, nên chưa xếp hạng được độ đúng. Qwen chạy bằng thư viện transformers chưa tối ưu, có thể nhanh hơn với bộ chạy khác.

## Giọng Việt VieNeu v3 Turbo, chạy trên CPU

| Bản | Tiếng đầu tiên | RTF | Lỗi từ khi nghe lại, Trúc Ly | Anh Khôi |
| --- | --- | --- | --- | --- |
| Thường | 217 đến 293ms | 0,46 đến 0,49 | 2,7% | 1,8% |
| int8 | 145 đến 189ms | 0,32 đến 0,34 | 0,9% | 6,3% |

Lỗi từ đo bằng cách cho Whisper turbo chép lại 8 câu (111 từ) mỗi giọng, nên chỉ là dấu hiệu.

### Giọng miền Nam (bản int8 / bản thường)

| Giọng | Giới | Lỗi từ khi nghe lại | Tốc độ, từ mỗi phút |
| --- | --- | --- | --- |
| Adam | Nam | 2,7% / 1,8% | 252 |
| Đức Trí | Nam | 3,6% / 2,7% | 187 |
| Thái Sơn | Nam | 4,5% / 8,1% | 231 |
| Minh Triết | Nam | 12,6% / 11,7% | 275 |
| Mỹ Duyên | Nữ | 2,7% / 0,9% | 207 |
| Kim Thanh | Nữ | 3,6% / 1,8% | 184 |
| Thục Đoan | Nữ | 8,1% / 8,1% | 238 |
| Thùy Dung | Nữ | 9,9% / 12,6% | 281 |

Whisper có thể nghe giọng miền Nam kém hơn, nên lỗi cao chưa chắc do giọng dở.

## Chọn tạm

- ASR: Whisper large-v3-turbo. Chốt sau khi đo tiếng Nhật, Trung, Hàn bằng giọng người thật.
- Giọng: ưu tiên miền Nam theo yêu cầu của chủ dự án. Mặc định là Adam (nam), giọng nữ là Mỹ Duyên, đều int8. Danh sách ở `runtime.toml`.

Chạy lại: `python m0/speech/asr_compare.py turbo THU_MUC`, `python m0/speech/tts_bench.py vieneu-turbo-int8 m0/out/voices`, `python m0/speech/tts_roundtrip.py`.
