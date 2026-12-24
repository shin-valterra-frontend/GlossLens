<p align="right"><a href="README.md">English</a> · <b>Tiếng Việt</b></p>

<h1 align="center"><img src="assets/glosslens.png" alt="Biểu tượng GlossLens" width="88"><br>GlossLens</h1>
<p align="center"><b>Bật lên là hiểu. Máy tính phát tiếng nước ngoài, bạn đọc và nghe tiếng Việt sau vài giây.</b></p>
<p align="center"><img alt="Giấy phép MIT" src="https://img.shields.io/badge/license-MIT-blue"> <img alt="Chạy trên Windows 11" src="https://img.shields.io/badge/platform-Windows%2011-0078D4"> <img alt="Chạy hoàn toàn trên máy" src="https://img.shields.io/badge/ch%E1%BA%A1y-ngay%20tr%C3%AAn%20m%C3%A1y-2ea44f"> <img alt="Giao diện 11 ngôn ngữ" src="https://img.shields.io/badge/giao%20di%E1%BB%87n-11%20ng%C3%B4n%20ng%E1%BB%AF-8250df"></p>
<p align="center"><img src="docs/hero.gif" width="860" alt="Người dẫn phim nói tiếng Anh, phụ đề tiếng Việt hiện trên khung kính trong ở cuối màn hình"></p>
<p align="center"><a href="#cài-bằng-một-lệnh"><b>Cài bằng một lệnh</b></a> · <a href="#xem-app-chạy"><b>Xem phim 22 giây</b></a> · <a href="#tự-build"><b>Tự build từ mã nguồn</b></a></p>

> **Dành cho người Việt xem video, livestream và họp bằng tiếng nước ngoài.** GlossLens nghe thẳng tiếng máy tính đang phát, nên dùng được với mọi app, kể cả khi không có phụ đề nào để bật.

<details><summary>Cũng hợp với bạn nếu</summary>

- **bạn đọc báo nước ngoài:** đặt kính lên trang, chữ Việt thay đúng chỗ chữ gốc.
- **bạn nói chuyện với người nước ngoài:** nói tiếng Việt vào micro, app đọc ra tiếng của họ.
- **bạn đang bận tay:** để một trong 12 giọng Việt đọc, tiếng gốc tự nhỏ lại.
</details>

## Vì sao chọn GlossLens

| | GlossLens | [Phụ đề trực tiếp của Windows](https://support.microsoft.com/accessibility/windows/use-live-captions-to-better-understand-audio) | [LiveCaptions Translator](https://github.com/SakiRinn/LiveCaptions-Translator) |
|---|---|---|---|
| Dịch sang tiếng Việt | Có | Không, chỉ sang tiếng Anh và tiếng Trung giản thể | Tùy dịch vụ dịch bạn chọn |
| Đọc bản dịch thành tiếng | Có, mỗi người nói một giọng | Không thấy ghi | Không thấy ghi |
| Tự hạ tiếng gốc khi đọc | Có | Không thấy ghi | Không thấy ghi |
| Dịch chữ trên màn hình | Có | Không thấy ghi | Không thấy ghi |
| Dịch ở đâu | Trên máy bạn | Trên máy bạn | Dịch vụ trên mạng, hoặc model bạn tự chạy |
| Cần gì | Card NVIDIA, tải khoảng 14 GB | Máy Copilot+ thì mới dịch được | Máy có phụ đề trực tiếp của Windows; nhẹ hơn nhiều |

<sub>Theo trang chính thức của từng sản phẩm, xem tháng 12/2026. "Không thấy ghi" nghĩa là trang có link ở trên không nhắc tới.</sub>

### Trước và sau

| Trước | Sau |
|---|---|
| <img src="docs/nghe-truoc.png" alt="Phim có người dẫn nói tiếng Anh, không có phụ đề"> | <img src="docs/nghe-sau.png" alt="Cũng phim đó, có hai dòng phụ đề tiếng Việt trên kính trong"> |
| <img src="docs/doc-truoc.png" alt="Bài báo tiếng Anh về xe điện nằm dưới kính, còn nguyên chữ gốc"> | <img src="docs/doc-sau.png" alt="Cũng bài đó bằng tiếng Việt, đúng vị trí cũ, số liệu và tên riêng in đậm có màu"> |

## Xem app chạy

<p align="center"><img src="docs/demo.gif" width="860" alt="Phim ngắn: phụ đề tiếng Việt trên phim, giọng Việt đọc và tiếng gốc nhỏ lại, xoay núm đổi nền tối sang sáng, nói tiếng Việt và app đáp bằng tiếng Anh"></p>

<table>
<tr><td width="50%"><img src="docs/giong-doc.png" alt="Hai thước đo âm thanh: tiếng gốc nhỏ lại khi giọng Việt đọc"></td><td><b>Nghe thay vì nhìn.</b> Mười hai giọng Việt đủ ba miền. Hai, ba người nói thì mỗi người một giọng, đúng nam nữ và giữ nguyên suốt buổi. Khi đọc, tiếng của app khác tự nhỏ lại rồi trở về như cũ.</td></tr>
<tr><td><img src="docs/dang-doc.gif" alt="Bài báo tiếng Anh đổi sang tiếng Việt, rồi hiện với nhiều cách nhấn từ"></td><td><b>Đọc báo ngay tại chỗ.</b> Tiêu đề, đoạn văn và bảng giữ nguyên vị trí. Chín cách nhấn số liệu, tên riêng và ý chính, bấm là đổi. Phụ đề khi nghe cũng có bảy cách.</td></tr>
<tr><td><img src="docs/micro.png" alt="Một câu tiếng Việt nói vào micro và bản dịch tiếng Anh trên kính"></td><td><b>Nói chuyện hai chiều.</b> Người kia nói tiếng Anh, bạn thấy tiếng Việt. Bạn nói tiếng Việt, app đọc tiếng Anh ra loa.</td></tr>
<tr><td><img src="docs/tuy-chon.png" alt="Bảng tùy chọn có ba núm: giọng Việt, tiếng gốc, nền phụ đề, và phần chọn phông chữ"></td><td><b>Đẹp theo ý bạn.</b> Sáu màu, sáu phông chữ, một núm xoay từ tối đặc qua kính trong đến sáng đặc. Giao diện có 11 ngôn ngữ.</td></tr>
</table>

<sub>Mọi hình do chính app vẽ, trên cảnh nền và bài báo tự dựng. Thời gian chờ trong phim được rút ngắn.</sub>

## Bên trong

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/arch-dark.svg">
  <img alt="Sơ đồ: tiếng máy tính hoặc micro đi vào Whisper turbo và Nemotron 3, chữ dưới kính đi vào bộ nhận chữ Windows; Gemma 4 12B dịch; kết quả hiện trên kính và được VieNeu-TTS v3 đọc" src="docs/arch-light.svg">
</picture>

## Tốc độ đo được

**Máy đo:** RTX 5060 Ti 16 GB, Core i5-14400F, RAM 32 GB, Windows 11, driver 595.79. **Bài thử:** một đoạn hội thoại tiếng Anh 49 giây của ba giọng máy nói liền không nghỉ, phát một lần qua app thật. **Độ trễ chưa đo với giọng người thật.** Riêng việc chia giọng đã thử với giọng thật: 12 cuộc nói chuyện ghép từ bản ghi LibriSpeech, một đến ba người, 206 vế câu, chạy một lần; không vế nào sai nam nữ và không ai bị đổi giọng.

| Chờ trung bình sau khi lời được nói | Dịch cả câu | Dịch từng vế (hiện nay) |
|---|---|---|
| Có chữ Việt | 5,4 giây | **2,6 giây** |
| Có giọng Việt | 6,4 giây | **3,9 giây** |
| Không được đọc vì quá trễ | 5 trên 11 câu | **1 trên 22 vế** |

Đang đọc, bài báo mẫu 15 khối: tiêu đề ra sau 0,3 giây, cả trang sau 5,2 giây, khi model đã nạp. Lần đầu nạp model mất khoảng 7 giây.

Cách đo, số liệu khác và lệnh để đo lại: [m0/KET-QUA-TOC-DO.md](m0/KET-QUA-TOC-DO.md), [m0/SO-SANH-MODEL.md](m0/SO-SANH-MODEL.md).

## Máy cần gì

| Máy | Tình trạng | Model dịch |
|---|---|---|
| Windows 11, card NVIDIA từ 11 GB bộ nhớ | Chạy tốt; app được làm trên card 16 GB | Gemma 4 12B |
| Windows 11, card NVIDIA dưới 11 GB | App tự chọn; chưa thử trên card thật cỡ này | Index-Translate 2B |
| Mac chip Apple, macOS 14 trở lên | Đang thử, chưa có lệnh cài chính thức | Gemma 4 E4B |
| Không có card NVIDIA | Chưa hỗ trợ | |

Cần thêm 22 GB ổ đĩa trống lúc cài, khoảng 15 GB sau khi xong.

## Cài bằng một lệnh

1. Mở PowerShell ở thư mục bạn muốn đặt app.
2. Chạy:

   ```powershell
   git clone https://github.com/shin-valterra-frontend/GlossLens.git; .\GlossLens\install.cmd
   ```

3. Mở **GlossLens** trên màn hình rồi bấm **Bật dịch**.

Mọi thứ tải vào đúng thư mục vừa clone, không đụng tới Python hay Ollama bạn đã có:

| Phần | Dung lượng | Nguồn |
|---|---|---|
| Python và thư viện | khoảng 0,6 GB | NuGet, PyPI |
| Thư viện NVIDIA | 1,2 GB | PyPI |
| Model nghe và giọng đọc | 2,4 GB | Hugging Face |
| Ollama | 1,8 GB | GitHub |
| Model dịch | 8 GB; card dưới 11 GB được chọn model nhỏ hơn nhiều | Ollama, Hugging Face |

Bị ngắt thì chạy lại `install.cmd`, phần đã tải được giữ. Muốn gỡ thì xóa thư mục `GlossLens` và lối tắt trên màn hình. Ollama còn để lại một cặp khóa nhỏ trong `.ollama` ở thư mục người dùng.

### Lần đầu mở và lỗi thường gặp

| Bạn thấy | Cách xử lý |
|---|---|
| Lần đầu mở hơi lâu | App đang nạp model. Các lần sau nhanh hơn. |
| "Không thấy card NVIDIA" lúc cài | Máy không có card hoặc driver. Cập nhật driver rồi chạy lại `install.cmd`. |
| Có phụ đề nhưng vài câu không được đọc | Người nói nhanh hơn giọng đọc. Câu quá trễ chỉ hiện chữ để không bị trễ dồn. |
| Ảnh chụp màn hình không thấy kính | Đúng như thiết kế: kính phải đọc hình phía sau nó, nên tự ẩn khỏi ảnh chụp và chia sẻ màn hình. |

### Phím tắt

| Phím | Việc |
|---|---|
| `Ctrl+Alt+D` | Bật hoặc tắt dịch |
| `Ctrl+Alt+R` | Đang nghe hoặc Đang đọc |
| `Ctrl+Alt+S` | Tiếng máy tính hoặc micro |
| `Ctrl+Alt+1` / `2` / `3` | Chỉ phụ đề / có giọng đọc / tắt tiếng gốc |

Kéo khung để di chuyển, kéo cạnh để đổi kích thước, lăn chuột trên núm để chỉnh từng chút.

## Riêng tư, dùng không cần mạng

- **Lời bạn nghe và bài bạn đọc không rời khỏi máy.** App không ghi âm, không ghi lời nói vào nhật ký.
- **Không thu thập dữ liệu, không tài khoản.** Mã của app chỉ kết nối tới model dịch ngay trên máy, địa chỉ `127.0.0.1:11539`.
- **Chỉ cần mạng lúc cài.** Sau đó model được nạp từ ổ đĩa ở chế độ không mạng. Chúng tôi chưa thử trọn vẹn khi đã rút mạng. Muốn tự kiểm tra, ngắt mạng sau khi cài rồi dùng app, hoặc xem `glosslens.exe` trong Resource Monitor của Windows.

## Giới hạn đã biết

- Chủ yếu được thử với tiếng Anh. Tiếng Nhật, Trung, Hàn chạy được nhưng chưa đo độ chính xác.
- **Đang đọc chưa được kiểm chứng trên trang web thật**, mới thử với trang tiếng Anh dựng sẵn. Cuộn trang thật là phần ít được thử nhất. Tiếng khác cần gói nhận chữ tương ứng của Windows.
- App đoán nam hay nữ theo cao độ và âm sắc. Ai có giọng ở khoảng giữa thì câu đầu có thể sai giọng. Khi rất nhiều người nói chen nhau, app có thể nhầm người này với người kia.
- Video có bảo vệ bản quyền (DRM) và nhiều màn hình chưa được thử.
- Muốn đọc câu trả lời bằng tiếng Nhật, Trung, Hàn thì cần cài giọng tương ứng của Windows.
- Phần nghe và phần dịch có thể sai. Đừng dựa vào chúng cho việc y tế, pháp lý hay an toàn.

## Đạo đức và sự đồng ý

- **Giọng đọc là giọng máy.** Đây là các giọng có sẵn của VieNeu-TTS. [Nhóm tác giả cho biết](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) người cho giọng đã đồng ý. GlossLens không nhân bản giọng của ai.
- **Cuộc nói chuyện của người khác:** hãy báo cho người trong cuộc họp biết bạn đang dùng dịch trực tiếp, và làm theo luật nơi bạn ở.
- Đừng dùng giọng đọc để giả làm người thật. GlossLens không gắn dấu nhận biết vào âm thanh, nên khi chia sẻ hãy nói rõ đó là giọng máy.

## Giấy phép và nguồn

Mã nguồn theo [giấy phép MIT](LICENSE). Những phần tải về lúc cài giữ giấy phép riêng:

| Phần | Giấy phép | Dùng thương mại |
|---|---|---|
| [faster-whisper-large-v3-turbo-ct2](https://huggingface.co/deepdml/faster-whisper-large-v3-turbo-ct2) | MIT | Được |
| [Gemma 4 12B](https://ollama.com/library/gemma4) | Apache 2.0 | Được |
| [Index-Translate 2B](https://huggingface.co/IndexTeam/Index-Translate-2B-GGUF) | Apache 2.0 | Được |
| [Nemotron 3 Diarization](https://huggingface.co/nvidia/Nemotron-3-Diarization) | OpenMDW 1.1 | Đọc giấy phép riêng |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) © Pham Nguyen Ngoc Bao | Apache 2.0 | Được |
| [MOSS-Audio-Tokenizer-Nano](https://huggingface.co/OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano-ONNX) | Apache 2.0 | Được |
| [Ollama](https://github.com/ollama/ollama) | MIT | Được |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [pywhispercpp](https://github.com/absadiki/pywhispercpp) (Mac) | MIT | Được |
| [Piper](https://github.com/OHF-Voice/piper1-gpl) (`piper-tts`) và dữ liệu espeak-ng | GPL-3.0-or-later | Đọc giấy phép riêng. Chạy trong tiến trình con riêng (`workers/piper_worker.py`), không link vào app MIT |
| Giọng Piper trong `data/voices` (xem `voice_registry.json`) | CC0 hoặc CC BY, theo từng giọng | Đọc thẻ model của từng giọng. Giọng có giấy phép khác (NC, AGPL, chưa rõ) mặc định tắt |
| cuBLAS, cuDNN | NVIDIA | Đọc giấy phép riêng |
| Be Vietnam Pro, Montserrat, Barlow, Playfair Display, Cormorant Garamond | SIL OFL 1.1 | Được |

Bảng này chỉ tóm tắt, không phải tư vấn pháp lý. Thiết kế nút theo bài [Liquid Glass Button](https://liquidglassdesign.com/blog/liquid-glass-button).

## Câu hỏi thường gặp

**Có mất tiền không?** Không. Không tài khoản, không gói trả phí.

**Dịch sang tiếng khác ngoài tiếng Việt được không?** Chưa. 11 ngôn ngữ là của nút và thông báo.

**Thêm thuật ngữ riêng được không?** Được. Thêm dòng vào `terminology/*.tsv`: từ gốc, phím tab, cách dịch.

**Dùng với Zoom, YouTube, trò chơi được không?** App nghe mọi tiếng máy tính phát ra nên không phụ thuộc vào app nào. Video có bảo vệ bản quyền chưa được thử.

**Card AMD, Intel hoặc không có card thì sao?** Chưa chạy được. Phần nghe trên Windows cần card NVIDIA.

## Tự build

Cài [Rust](https://rustup.rs) rồi chạy:

```powershell
cargo test
cargo build --release
copy target\release\glosslens.exe bin\
```

`crates/` là app Rust, `workers/` là các tiến trình Python nghe, dịch và đọc, `m0/` là phép thử và công cụ đo. Đặc tả đầy đủ ở [DAC-TA.md](DAC-TA.md).

## Góp sức

Hữu ích nhất lúc này là kết quả chạy trên máy khác, và người bản ngữ sửa lại chữ trên giao diện. Xem [CONTRIBUTING.md](CONTRIBUTING.md), [báo lỗi hoặc góp ý](https://github.com/shin-valterra-frontend/GlossLens/issues/new/choose), hoặc [nhật ký thay đổi](CHANGELOG.md).

**Sắp tới:** bản cho Mac, đo độ trễ với giọng người thật, đo độ chính xác tiếng Nhật, Trung, Hàn.

Nếu GlossLens giúp được bạn, một ngôi sao sẽ giúp người khác tìm thấy nó.
