<div align="center">

# GlossLens

**Bật lên là hiểu. Video, họp, livestream tiếng nước ngoài có ngay phụ đề và giọng đọc tiếng Việt.**

<sub><i>gloss</i>: lời chú dịch ghi bên cạnh nguyên bản, và cũng là độ bóng của mặt kính. <i>lens</i>: thấu kính.</sub>

Chạy hoàn toàn trên máy bạn · Không tài khoản · Miễn phí, mã nguồn mở

[Cài bằng một lệnh](#cài-bằng-một-lệnh) · [Cách dùng](#dùng) · [Câu hỏi thường gặp](#câu-hỏi-thường-gặp) · [English](#english)

<img src="docs/demo.gif" width="860" alt="Phim ngắn: phụ đề tiếng Việt hiện trên video, giọng Việt đọc và tiếng gốc nhỏ lại, đổi nền tối sang sáng, nói tiếng Việt qua micro và app đáp bằng tiếng Anh">

</div>

## Bạn có gặp cảnh này không?

- Video hướng dẫn hay nhất lại bằng tiếng Anh, mà phụ đề tự dịch thì dính chùm, đọc không kịp.
- Đang làm việc khác nên không nhìn màn hình được, chỉ muốn **nghe** tiếng Việt.
- Livestream, cuộc họp, trò chơi: chẳng có phụ đề nào để bật.
- Không muốn gửi cuộc họp của mình lên máy chủ của ai.

GlossLens nghe thẳng tiếng máy tính đang phát, nên **app nào phát ra tiếng là dịch được**, không cần tiện ích trình duyệt.

## Làm được gì

<table>
<tr><td width="50%"><img src="docs/phu-de.png" alt="Phụ đề tiếng Việt trên khung kính trong suốt"></td><td>

### Phụ đề đọc là hiểu
Mỗi dòng là một ý trọn vẹn, tối đa hai dòng một lần. Khung trong như kính, kéo đi đâu cũng được, kéo cạnh để đổi kích thước, chữ tự vừa khung.
</td></tr>
<tr><td><img src="docs/giong-doc.png" alt="Tiếng gốc nhỏ lại khi giọng Việt đọc"></td><td>

### Nghe thay vì nhìn
Năm giọng Việt, nam và nữ. Khi đọc, tiếng gốc tự nhỏ lại rồi trở về như cũ. Thấy còn to, xoay núm cho vừa tai. Bạn cứ làm việc khác.
</td></tr>
<tr><td><img src="docs/micro.png" alt="Nói tiếng Việt vào micro, app hiện và đọc tiếng Anh"></td><td>

### Nói chuyện hai chiều
Cắm micro vào: người kia nói tiếng Anh, bạn thấy tiếng Việt; bạn nói tiếng Việt, app đọc tiếng Anh ra loa.
</td></tr>
<tr><td><img src="docs/tuy-chon.png" alt="Bảng tùy chọn với ba núm xoay: giọng Việt, tiếng gốc, nền phụ đề; bên dưới là giọng đọc, phông chữ, màu"></td><td>

### Đẹp theo ý bạn
Sáu màu, sáu phông chữ đủ dấu tiếng Việt, một núm xoay từ tối đặc qua kính trong đến sáng đặc. Chữ luôn giữ độ tương phản dễ đọc.
</td></tr>
</table>

<sub>Hình và phim dựng từ giao diện thật của app trên cảnh nền vẽ sẵn, thời gian trong phim được rút ngắn.</sub>

## Cài bằng một lệnh

Mở PowerShell ở nơi bạn muốn đặt app rồi chạy:

```powershell
git clone https://github.com/shin-valterra-frontend/GlossLens.git; .\GlossLens\install.cmd
```

Lệnh này tải khoảng 14 GB (Python, thư viện, model nghe, model dịch, giọng đọc, Ollama) vào đúng thư mục vừa clone, không đụng tới Python hay Ollama bạn đã có. Bị ngắt thì chạy lại `install.cmd`, phần đã tải được giữ. Xong thì mở **GlossLens** trên màn hình.

**Máy cần:** Windows 11, card NVIDIA có khoảng 12 GB bộ nhớ trở lên với driver mới, 22 GB ổ đĩa trống lúc cài.

### Mac chip Apple (bản thử)

Mở Terminal ở nơi bạn muốn đặt app rồi chạy:

```bash
git clone https://github.com/shin-valterra-frontend/GlossLens.git && bash GlossLens/install.sh
```

Lệnh này tải khoảng 9 GB vào đúng thư mục vừa clone. Lần đầu mở, macOS hỏi quyền **Ghi màn hình**: bật cho GlossLens rồi mở lại app.

**Máy cần:** Mac chip M1 trở lên, 16 GB bộ nhớ, macOS 14 trở lên, 14 GB ổ đĩa trống lúc cài. Bản này mới chạy trên máy Mac ảo, chưa đo tốc độ trên máy thật.

## Dùng

Trên Mac, `Alt` là phím `Option`.

| Việc | Cách làm |
|---|---|
| Bật hoặc tắt dịch | nút **Bật dịch**, hoặc `Ctrl+Alt+D` |
| Chuyển giữa tiếng máy tính và micro | nút **Máy tính/Micro**, hoặc `Ctrl+Alt+S` |
| Chỉ phụ đề / có giọng đọc / tắt tiếng gốc | `Ctrl+Alt+1` / `2` / `3` |
| Đổi giọng, phông chữ, màu, độ to và độ trong của nền | **Tùy chọn**, xoay núm hoặc lăn chuột trên núm |
| Di chuyển, đổi kích thước | kéo khung; kéo cạnh hoặc góc; lăn chuột |

- Khi giọng Việt đọc, tiếng của các app khác tự nhỏ lại rồi trở về như cũ, kể cả khi app bị tắt đột ngột.
- **Micro hai chiều:** người kia nói tiếng nước ngoài thì hiện tiếng Việt; bạn nói tiếng Việt thì app đọc bản dịch ra loa.
- **Thuật ngữ:** thêm dòng vào `terminology/*.tsv` (từ gốc, tab, cách dịch). Thêm `_` trước tên file để tắt.

## Câu hỏi thường gặp

**Có chậm không?** Thường khoảng 1 đến 3 giây sau khi người nói dứt câu, đo trên RTX 5060 Ti 16 GB. Người nói nhanh liên tục thì một số câu chỉ hiện chữ, không đọc, để không bị trễ dồn.

**Có cần mạng không?** Chỉ lúc cài. Sau đó mọi thứ chạy trên máy.

**Máy yếu hơn có dùng được không?** Trên Windows bắt buộc có card NVIDIA. Dưới 12 GB bộ nhớ thì phần dịch sẽ chậm.

**Dịch từ tiếng nào?** Đến nay chủ yếu được thử với tiếng Anh. Tiếng Nhật, Trung, Hàn chạy được nhưng chưa đo độ chính xác.

**Sao chụp màn hình không thấy phụ đề?** Khung kính phải đọc hình phía sau nó, nên trên Windows app tự ẩn khỏi ảnh chụp và chia sẻ màn hình. Trên Mac thì vẫn thấy.

**Gỡ thế nào?** Xóa thư mục `GlossLens` và lối tắt trên màn hình. Ngoài thư mục đó chỉ còn một cặp khóa nhỏ Ollama tạo trong `.ollama` ở thư mục người dùng.

## Giới hạn đã biết

- Bản Mac chưa hạ được tiếng gốc khi giọng Việt đọc, và dùng model dịch nhỏ hơn (Gemma 4 E4B).
- Để đọc bản dịch ngược sang tiếng Nhật, Trung, Hàn cần cài thêm giọng của Windows.
- Video có bản quyền được bảo vệ (DRM) và nhiều màn hình chưa được thử.

## Riêng tư

App không ghi âm, không lưu lời nói. Âm thanh và bản dịch không rời khỏi máy bạn. Chỉ lúc cài mới tải file từ NuGet, PyPI, Hugging Face và GitHub.

## Bên trong

```
tiếng máy tính / micro ─ WASAPI ─► faster-whisper large-v3-turbo ─► Gemma 4 12B (Ollama) ─► phụ đề, VieNeu-TTS v3
```

`crates/` là app Rust (winit, wgpu, WASAPI, Windows Graphics Capture), `workers/` là hai tiến trình Python nghe–dịch và đọc, `m0/` là các phép thử và công cụ đo. Đặc tả đầy đủ ở [DAC-TA.md](DAC-TA.md).

Tự build: cài [Rust](https://rustup.rs), chạy `cargo build --release`, rồi chép `target/release/glosslens.exe` vào `bin/`. Kiểm thử: `cargo test`.

## Giấy phép và nguồn

Mã nguồn theo giấy phép [MIT](LICENSE). Những phần được tải khi cài giữ giấy phép riêng:

| Phần | Giấy phép |
|---|---|
| [faster-whisper-large-v3-turbo-ct2](https://huggingface.co/deepdml/faster-whisper-large-v3-turbo-ct2) | MIT |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [pywhispercpp](https://github.com/absadiki/pywhispercpp) (bản Mac) | MIT |
| [Gemma 4 12B, E4B](https://ollama.com/library/gemma4) | Apache 2.0 |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) | Apache 2.0 |
| [MOSS-Audio-Tokenizer-Nano](https://huggingface.co/OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano-ONNX) | Apache 2.0 |
| [Ollama](https://github.com/ollama/ollama) | MIT |
| cuBLAS, cuDNN | giấy phép riêng của NVIDIA |
| Be Vietnam Pro, Montserrat, Barlow, Playfair Display, Cormorant Garamond (có sẵn trong repo) | SIL OFL 1.1 |

Thiết kế nút theo bài [Liquid Glass Button](https://liquidglassdesign.com/blog/liquid-glass-button).

## English

GlossLens captures whatever your PC plays, or a microphone, transcribes it, translates it to Vietnamese, shows it on a glass overlay and reads it aloud while turning other apps down. Everything runs locally.

Requirements: Windows 11, an NVIDIA GPU with about 12 GB of memory, 22 GB of free disk during setup.

```powershell
git clone https://github.com/shin-valterra-frontend/GlossLens.git; .\GlossLens\install.cmd
```

Setup downloads about 14 GB into the cloned folder and leaves any Python or Ollama you already have alone.

Macs with an Apple chip (early version: 16 GB of memory, macOS 14 or later, no ducking yet, speed not measured on a real Mac):

```bash
git clone https://github.com/shin-valterra-frontend/GlossLens.git && bash GlossLens/install.sh
```
