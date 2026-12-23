# Bàn giao: làm tiếp trên MacBook

Viết ngày 23/12/2026. Đọc file này trước, rồi tới [DAC-TA.md](../DAC-TA.md) khi cần chi tiết. Mọi phần đã làm nằm ở nhánh `main`.

## GlossLens là gì

App máy tính dịch tiếng nước ngoài sang tiếng Việt ngay lúc nghe: phụ đề trên khung kính trong, giọng Việt đọc, tiếng gốc tự nhỏ lại. Chạy hoàn toàn trên máy, không gửi gì lên mạng. App viết bằng Rust (winit, wgpu, không webview), phần nhận dạng, dịch và đọc là các tiến trình Python trong `workers/`. Người dùng chỉ bật hoặc tắt, còn lại app tự lo và tự hồi phục.

## Đang ở đâu

| Phần | Windows | Mac chip Apple |
|---|---|---|
| Cửa sổ, kính, phông chữ, bảng ba núm | xong, đã duyệt | chạy được trên máy Mac ảo macOS 15 và 26 |
| Nghe tiếng máy tính | xong | nghe được trên máy Mac ảo macOS 15 và 26, chưa thử trên máy thật |
| Micro | xong, chưa thử micro USB thật | viết rồi, chưa thử |
| Nhận dạng tiếng nói | faster-whisper large-v3-turbo | whisper.cpp, cùng model. Ra đúng chữ Anh, Nhật khi thử riêng; chưa đo tốc độ trên M1 thật |
| Dịch | Gemma 4 12B, máy yếu dùng Index-Translate 2B | Gemma 4 E4B, chưa chạy thật trên Mac (máy ảo chỉ có 7 GB) |
| Giọng đọc | VieNeu, 12 giọng, mỗi người khóa một giọng đúng nam nữ | chạy được, tiếng đầu tiên sau khoảng 0,3 giây trên máy ảo |
| Bỏ ngôn ngữ ngoài danh sách (Việt, Anh, Trung, Đức, Nhật, Pháp, Hàn) | code xong, kiểm tra Python và cargo test; chưa chạy app trên trang thật | chưa có |
| Hạ tiếng gốc khi đọc | xong, tự động hoặc xoay núm | **chưa có**, bảng tùy chọn ghi rõ điều này |
| Đang đọc (dịch chữ dưới kính) | xong giao diện đã duyệt, chạy với trang tiếng Anh; bản mới mới thử trên trang vẽ sẵn, chưa cuộn trang thật | chưa có |
| Lệnh cài | `install.cmd` | `install.sh`, chạy trọn 6 bước trên máy ảo với model dịch nhỏ |

## Việc đầu tiên trên MacBook

Máy cần macOS 14 trở lên, 16 GB bộ nhớ, khoảng 14 GB ổ đĩa trống. Xem bản macOS: bấm quả táo, "Giới thiệu về máy Mac này".

```bash
xcode-select --install                 # nếu chưa có công cụ dòng lệnh
curl https://sh.rustup.rs -sSf | sh    # Rust, để tự build
git clone https://github.com/shin-valterra-frontend/GlossLens.git && cd GlossLens
bash install.sh                        # tải khoảng 9 GB; chưa có bản dựng sẵn nên bước này tự build app
```

Mở app, bật quyền **Ghi màn hình** cho GlossLens trong Cài đặt hệ thống, mục Quyền riêng tư và bảo mật, rồi mở lại app. Mỗi lần build lại, app có chữ ký mới nên macOS có thể hỏi quyền lại.

Thử theo thứ tự, vì bước sau cần bước trước:

1. **Nghe tiếng máy:** mở một video tiếng Anh, bấm **Bật dịch**. Nhật ký ở `data/app.log`. Muốn xem app có nhận được âm thanh không, chạy
   `KD_AUTO=on KD_EXIT=60 GlossLens.app/Contents/MacOS/glosslens` trong Terminal: nó in `sound capture: first sound block`, và `heard up to ...` trong `data/app.log`. Nếu không có dòng nào thì lỗi ở `crates/audio-capture/src/mac.rs`.
2. **Tốc độ:** đo từ lúc dứt câu tới lúc có chữ và có tiếng (các dòng `final`, `vi`, `first audio` trong `data/app.log`). Chậm quá thì thử model nghe nhỏ hơn qua `KD_GGML`, hoặc model dịch khác qua `KD_MT`.
3. **Kính:** kéo khung qua video toàn màn hình, xoay núm nền từ -100 tới +100, xem khung có mượt không (màn hình Retina nhiều điểm ảnh gấp bốn).
4. **Phím tắt** Control+Option+D, S, 1, 2, 3; micro hai chiều; giọng đọc tiếng nước ngoài (dùng giọng của macOS).
5. Đóng app và tắt đột ngột app: không được để lại `ollama` hay `speech.py` chạy ngầm.

## Mac: nghe tiếng đã sửa, còn phải thử trên máy thật

- Lỗi trước đây là của app: macOS có gửi khối âm thanh nhưng `samples()` trong `crates/audio-capture/src/mac.rs` đọc không ra. Đã sửa ở commit `6ee763c`. Trên cả hai máy Mac ảo, `app.log` nay ghi `heard up to 0.79`.
- Trên macOS 15, app đã nghe rồi ra được câu chữ, nhưng nhận nhầm một phần sang tiếng Nga và mất 36 giây. Lần thử đó dùng model nghe nhỏ nhất (`ggml-base`), chạy không có card hình. Trên macOS 26, phần nghe hiểu sẵn sàng quá trễ nên chưa ra câu nào.
- **Chưa thấy trọn chuỗi nghe, dịch, đọc trong app trên Mac.** Model dịch 1B dùng để thử còn dịch sang tiếng Nga và tiếng Hàn thay vì tiếng Việt. Máy thật chạy model lớn, nên phải xem lại cả hai điểm này: nhận đúng tiếng Anh, và bản dịch là tiếng Việt.
- Hạ tiếng gốc trên Mac: đường khả thi là Core Audio process tap (macOS 14.4 trở lên), tắt tiếng app khác rồi app tự phát lại nhỏ hơn.

## Chưa chốt

**Việc còn lại, đã rõ cách làm**
- Ngôn ngữ giao diện (`crates/app/src/i18n.rs`) là bản dịch máy, nên nhờ người bản ngữ xem trước khi quảng bá ở nước ngoài.
- Đang đọc trên Mac: dùng Vision của Apple để nhận chữ (`crates/lens/src/mac.rs` còn trống). Bộ nhận chữ của Windows chỉ có tiếng Anh trên máy phát triển.
- Hạ tiếng gốc trên Mac, xem phần process tap ở trên.
- Sau khi chạy ổn trên MacBook thật, làm bản dựng sẵn cho Mac: chép `GlossLens-mac.zip` từ nhánh kết quả vào `bin/`, rồi README mới công bố lệnh cài cho Mac.
- Trang giới thiệu đã viết lại theo skill `github-trinh-bay-ma-nguon`. Việc còn thiếu nằm ở [CHECKLIST-RELEASE.md](CHECKLIST-RELEASE.md) và [CHECKLIST-MEDIA.md](CHECKLIST-MEDIA.md): vài ô chủ repo điền trên GitHub, phim 60 giây, các số chưa đo.
- `install.ps1` đã đổi theo các model mới nhưng chưa thử lại trên một máy sạch.
- Kính Đang đọc (cách B, 23/12/2026): mỗi khối chữ có miếng kính mờ riêng, phần còn lại của trang hiện rõ. Đã thử bằng ảnh dựng off-screen. Chưa kiểm tra trên màn hình thật: mở rộng cửa sổ theo kích thước kính, vùng bắt mép 10 px và góc 26 px, và độ rõ của ảnh/video dưới kính. Viền từng miếng kính còn thấy rõ, và một tiêu đề có thể lệch khỏi miếng kính.

**Chưa đo được bao giờ**
- Podcast thật dài (khóa giọng mới thử với bản ghi LibriSpeech ghép lại và VoxConverse; ở VoxConverse, tới 16 người chen nhau, 3,7% vế lạc sang giọng khác); độ trễ với giọng người thật; độ chính xác tiếng Nhật, Trung, Hàn; micro USB thật; video DRM; nhiều màn hình; màn hình cảm ứng; máy Windows thứ hai.

## Đã chốt, đừng làm lại

- Giao diện Đang đọc theo [mẫu 5](mau/dang-doc-mau-5.html): 9 cách trình bày trên dải nút dưới kính, đậm và đổi màu là mặc định. Số liệu và tên riêng tìm bằng quy tắc trong `crates/app/src/emph.rs`, ý chính do Gemma 12B đánh dấu (`workers/lens.py`). Chữ nhiều màu vẽ ở `crates/overlay/src/rich.rs`.
- Khi ẩn nút, dấu gọi lại là ba vạch mảnh phát sáng, không nền, không viền đen.
- Tên GlossLens, giấy phép MIT, repo công khai. Commit dùng địa chỉ noreply của GitHub, không đưa email hay tên thật vào repo.
- Giao diện: bảng "bàn chỉnh âm" ba núm trên nhiều lớp kính, mọi nút là chữ nhật bo tròn, không dùng viên thuốc. Thiết kế mới phải đưa mẫu bấm được để duyệt trước khi sửa app.
- Đang nghe và Đang đọc dùng chung một kiểu nền kính, cùng núm: -100 tối đặc, 0 kính trong, +100 sáng đặc, giá trị trong `[veil]` của `glass.tokens.toml`. Ở hai đầu, nền che kín phía sau, kể cả ảnh trong bài.
- Từ quan trọng: đậm và đổi màu là mặc định ở cả hai chế độ. Đang nghe có 7 kiểu, Đang đọc có 9, chọn riêng.
- Phông thẳng, cứng cáp: Be Vietnam Pro mặc định, Montserrat, Barlow. Ba phông cũ xếp sau.
- Giọng: chỉ thêm, không bỏ. Adam, Đức Trí, Mỹ Duyên, Trúc Ly phải còn. Kim Thanh đã bị loại.
- Dịch và đọc theo từng vế, mỗi người nói một giọng, tự chọn model theo phần cứng.
- Không ghi âm lưu trữ, không gửi âm thanh lên mạng, không can thiệp nội dung app nguồn. Lời nói không được ghi vào nhật ký, trừ khi chạy thử.
- Tải model hoặc file lớn phải hỏi trước, nói rõ nguồn và dung lượng.

## Bản đồ mã nguồn

- Phần khác nhau giữa hai hệ điều hành nằm thành cặp: `crates/app/src/sys/{win,mac}.rs`, `crates/overlay/src/live/{win,mac}.rs` (hình sau kính), `crates/overlay/src/text/{gdi,coretext}.rs` (chữ), `crates/audio-capture/src/{win,mac}.rs`, `crates/mixer/src/{win,mac}.rs`, `crates/lens/src/{win,mac}.rs`.
- Giao diện: `crates/app/src/ui.rs`, hiệu ứng: `crates/overlay/src/glass.wgsl`, số liệu thiết kế: `glass.tokens.toml`, giọng và âm lượng: `runtime.toml`.
- Nghe, dịch, đọc: `workers/speech.py` (trên Mac gọi `whisper_mac.py`), `mt.py`, `diar.py`, `tts.py`, `lens.py`.
- Kiểm thử chung: `cargo test`. Trên Windows: `m0/test_look.py` (chụp giao diện mà không hiện gì lên màn hình), `m0/test_clicks.py` (đặt `KD_AWAY=1` để cửa sổ nằm ngoài màn hình), `test_veil.py`, `test_guard.py`, `e2e.py`. Trên Mac: `tools/ci_mac.sh` với `build`, `look`, `install`, `use`.
- Đẩy lên nhánh `macos` thì GitHub tự build và thử trên hai máy Mac ảo, kết quả về nhánh `results-macos-15` và `results-macos-26`.
- Sau khi sửa mã chạy trên Windows: `bash tools/build_public.sh` để cập nhật `bin/glosslens.exe` trước khi đẩy `main`.
