# Kết quả M0

Đo ngày 23/12/2026 trên i5-14400F, RTX 5060 Ti 16GB, Windows 11 bản 26100.
Nhãn: [Certain] là đo trực tiếp, [Likely] là suy ra từ số đo, [Guessing] là phỏng đoán.

## Quyết định ducking

Hạ âm lượng phiên của app nguồn, rồi nhân gain nghịch trước ASR. Không tự phát lại âm nguồn.
Nhánh chính trong đặc tả (tắt tiếng phiên rồi phát lại qua mixer) không dựng được, vì tắt tiếng phiên thì đầu bắt cũng im hẳn. [Certain]

- Mọi app khác bị hạ theo **cùng một tỉ lệ**, nên một hệ số bù đúng cho cả bản trộn.
- Preset Mute là hạ -60 dB, không phải tắt tiếng thật. Giới hạn -18 dB trong đặc tả không còn cần.
- Không phát lại nên hình và tiếng gốc không lệch nhau.

## Số đo

| Hạng mục | Kết quả | Nhãn |
| --- | --- | --- |
| Hạ phiên -12 / -18 / -40 dB | Đầu bắt giảm đúng 12 / 18 / 40 dB | [Certain] |
| Tắt tiếng phiên | Đầu bắt im hẳn (-180 dB) | [Certain] |
| Âm lượng chính và mute của thiết bị (đo trên VB-Cable) | Đầu bắt không đổi | [Certain] |
| Loại trừ chính ứng dụng | Tiếng của ứng dụng ở -180 dB, nguồn khác không đổi | [Certain] |
| Bù gain từ -12 tới -80 dB | Mức trở lại đúng, sai số còn khoảng -160 dBFS | [Certain] |
| Bù trong lúc hạ dần 80ms | Lệch tối đa 1,5 dB | [Certain] |
| Trễ nếu tự phát lại qua mixer | 51 đến 71ms (ngưỡng 80ms), không hụt đệm | [Certain] |
| ASR faster-whisper small, GPU | Trung vị 172ms mỗi câu, khoảng 0,8GB VRAM | [Certain] |
| WGC vùng 960x220, video 60fps | 50fps mặc định, 57fps khi đặt MinUpdateInterval 1ms | [Certain] |
| Tải GPU của WGC khi phát 4K60 | Không tách được khỏi nhiễu (khoảng 13% có và không có WGC) | [Certain] |
| Loại lớp phủ khỏi ảnh chụp | WDA_EXCLUDEFROMCAPTURE chạy đúng, tắt được viền vàng | [Certain] |

WGC không có chế độ chỉ chụp một vùng: nó chụp cả màn hình hoặc cả cửa sổ, ứng dụng chỉ chép ra phần cần.

### Lớp phủ wgpu, ba tính năng cùng lúc

Cửa sổ winit 0.30.13 + wgpu 31.0.1, DX12, `DxgiFromVisual`. Quyết định: giữ wgpu cho `overlay`, không cần phương án B tự dựng DirectComposition.

| Kiểm tra | Kết quả | Nhãn |
| --- | --- | --- |
| Trong suốt từng điểm ảnh (0%, 50%, 100%) | Đúng màu, sai số 1/255 | [Certain] |
| Nhấp xuyên qua, bấm chuột thật vào app ở tiến trình khác | App bên dưới nhận 2/2 lần bấm | [Certain] |
| Ẩn khỏi WGC khi hai tính năng trên đang bật | Ảnh chụp chỉ còn nền bên dưới | [Certain] |
| Tắt nhấp xuyên qua để dùng thanh điều khiển | Lớp phủ nhận lại 2/2 lần bấm | [Certain] |
| Tốc độ vẽ khi bật cả ba | 60fps | [Certain] |
| Mắt người vẫn thấy lớp phủ khi đang ẩn khỏi ảnh chụp | Không chụp lại được để chứng minh; tắt ẩn thì hình hiện lại đúng | [Likely] |

winit bật `WS_EX_LAYERED` cùng `WS_EX_TRANSPARENT`; trên máy này nó không phá việc ẩn khỏi ảnh chụp. Chưa thử nhiều màn hình, DPI lẻ, HDR hay app toàn màn hình độc quyền.

### ASR, tỉ lệ lỗi từ (%)

| Loại âm thanh | Gốc | -18 dB không bù | -18 dB + bù | -60 dB + bù |
| --- | --- | --- | --- | --- |
| Lời sạch | 0,0 | 0,0 | 0,0 | 0,0 |
| Có nhạc nền | 0,0 | 0,0 | 0,0 | 0,0 |
| Chồng tiếng | 0,7 | 0,7 | 0,7 | 0,7 |
| Thì thầm | 0,0 | 0,0 | 0,0 | 0,0 |

Đây là 10 câu tiếng Anh do máy đọc, nhạc và tiếng thì thầm là giả lập. Phép thử cho thấy việc hạ rồi bù không làm giảm chất lượng. Nó **không** cho biết model nào đủ tốt với phim thật.

### Giọng Việt, chạy trên CPU, không tốn VRAM

RTF là thời gian sinh chia cho độ dài âm thanh. Trên 1,0 là chậm hơn lời nói.

| Bộ giọng | Tiếng đầu tiên | RTF | Kết luận |
| --- | --- | --- | --- |
| VieNeu v3 Turbo | 209 đến 279ms | 0,45 | Chọn |
| VieNeu v3 Nano | 434 đến 642ms | 0,15 đến 0,26 | Dự phòng khi CPU bận |
| ZeroTTS | 119 đến 151ms | 1,02 đến 1,06 | Loại, sẽ tụt dần khi nói liên tục |

Khi ASR chạy dồn liên tục cùng lúc (nặng hơn thực tế), Turbo xuống 362 đến 649ms và RTF 0,58 đến 1,04. CPU là chỗ dễ nghẽn nhất. [Likely]

### Ngân sách trễ, tính từ cuối câu

ASR 0,17s và TTS 0,2 đến 0,65s, chưa gồm thời gian chờ VAD chốt câu và gọi API dịch (chưa đo). Ngưỡng 5000ms giữ nguyên, chốt lại ở M3.

## Rủi ro tìm ra khi đo, đã xử lý

Windows nhớ âm lượng của từng app. Nếu ứng dụng này chết lúc đang hạ tiếng, trình duyệt sẽ nhỏ tiếng mãi, kể cả sau khi mở lại. `Ducker` ghi mức gốc xuống đĩa trước khi hạ và tự trả lại ở lần chạy sau. `m0/test_duck_recovery.sh` kiểm việc này: thoát thường, bị giết giữa chừng, người dùng kéo thanh âm lượng lúc đang hạ, app nguồn bị đóng rồi mở lại. Tất cả đạt.

## Checklist nghiệm thu M0

- [x] Không vòng lặp tiếng ở đầu bắt
- [x] Lệch hình và tiếng không quá 80ms (nhánh đã chọn không phát lại nên không cộng trễ)
- [x] Hạ rồi bù không làm tăng lỗi ASR trên bốn loại âm thanh giả lập
- [x] Bảng số liệu và quyết định ducking
- [x] VRAM của ASR và TTS (đo bằng NVML)
- [ ] VRAM của model dịch chạy máy: chưa đo
- [ ] Người nghe chọn giọng Việt
- [ ] ASR trên phim và stream thật, tiếng Nhật, Trung, Hàn, Anh (đầu M1)
- [ ] Âm thanh DRM, app dùng chế độ độc quyền, âm thanh không gian: chưa thử
- [ ] Trình duyệt và ứng dụng họp thật làm nguồn: chưa thử, mới thử với app phát âm chuẩn

## Còn phải làm khi dựng thật

- Tự chuyển sang chỉ phụ đề khi app nguồn dùng chế độ độc quyền, vì lúc đó không hạ tiếng được.
- Tiến trình canh nhỏ để trả âm lượng ngay khi ứng dụng chết, không đợi lần mở sau.
- Không hạ riêng từng tab trình duyệt được, chỉ hạ cả trình duyệt. [Likely]
- So sánh ASR ở M1: large-v3-turbo, Qwen3-ASR 0.6B và 1.7B.

## Chạy lại

```
cargo test --workspace
cargo build --release
bash m0/test_duck_recovery.sh
python m0/test_overlay.py   # hiện hai cửa sổ nhỏ và tự bấm chuột khoảng 20 giây
```
