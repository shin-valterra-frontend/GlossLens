# Dịch video thời gian thực: Rust và kính lỏng

Tài liệu bàn giao cho Claude Opus 5.5 và agent code · Windows 11, RTX 5060 Ti 16GB · 23/12/2026

> **Bản sửa sau M0, 23/12/2026.** Mục 3, 5, 7, 12, 13 đã sửa theo quyết định của chủ dự án và số đo trong `m0/KET-QUA-M0.md`. Chỗ sửa có ghi "(sửa sau M0)".

## 1. Cách dùng tài liệu này

Bạn là kỹ sư dựng một ứng dụng desktop nhỏ bằng Rust. Hãy đọc hết trước khi viết mã. Phần kính lỏng tham chiếu một tài liệu thiết kế riêng, không kèm trong repo; các số cần dùng đã nằm trong `glass.tokens.toml`.

Nhãn độ tin cậy: **\[chốt\]** là quyết định của chủ dự án, **\[đề xuất\]** là mặc định mình đưa ra và chỉnh được, **\[chưa xác minh\]** là điều phải đo hoặc thử trước khi tin.

Làm theo thứ tự ở mục 12. Cột mốc M0 (các phép thử kỹ thuật) phải xong trước mọi thứ khác.

## 2. Sản phẩm

Ứng dụng desktop nhỏ dịch thời gian thực mọi luồng video hoặc âm thanh ngoại ngữ trên máy (trình duyệt, trình phát video, ứng dụng họp, livestream) sang tiếng Việt chuẩn. Kết quả hiện thành phụ đề trên một lớp phủ kính lỏng, đồng thời phát giọng đọc tiếng Việt song song, tiếng gốc tự hạ nhỏ để không chồng tiếng.

**Không làm:** không ghi âm lưu trữ, không gửi âm thanh thô lên mạng, không chỉnh sửa hay can thiệp nội dung ứng dụng nguồn. Chỉ nghe, dịch và hiển thị.

## 3. Mặc định đã chốt

| Hạng mục | Mặc định | Trạng thái |
| --- | --- | --- |
| Hệ điều hành, giao diện | Windows 11. Rust với winit, wgpu, egui. Không dùng webview | \[chốt\] |
| Ducking | (sửa sau M0) Hạ âm lượng phiên của app nguồn theo duck\_db (mặc định -12 dB, preset Mute là -60 dB), bù gain nghịch trước ASR | \[chốt\] |
| Nhịp giọng | Tăng tốc giọng đọc Việt tối đa 1.25x | \[chốt\] |
| Chạy máy hay mạng | Nhận diện giọng và đọc giọng chạy trên máy. Dịch gọi API theo mặc định, có công tắc chuyển sang model dịch chạy máy | \[chốt\] |
| Quản lý VRAM | Chỉ giữ thường trú đúng model của luồng thời gian thực (ASR và TTS). Model dịch chạy máy nạp theo nhu cầu và tự gỡ (xem mục 6) | \[chốt, đã sửa\] |
| Tiếng Việt | Trung tính kiểu phát thanh, đổi được Bắc hoặc Nam. Mỗi lĩnh vực có file thuật ngữ riêng | \[chốt\] |
| Chế độ | Ba chế độ đổi bằng phím tắt: Chỉ phụ đề, Phụ đề và giọng, Tắt tiếng gốc | \[chốt\] |
| Bị trễ | Phụ đề không bao giờ bỏ. (sửa sau M0) Tuổi tính từ cuối câu gốc; quá 5 giây thì bỏ âm thanh nhưng giữ phụ đề, gần ngưỡng thì tăng tốc | \[chốt, 5 giây là tạm thời\] |
| Kính | Làm mờ 16px, scrim đổi theo độ sáng nền, thanh trượt độ trong. Dự phòng DRM theo mục 8 | \[chốt, đã sửa\] |

## 4. Kiến trúc luồng

Bảy tầng nối bằng hàng đợi, mỗi tầng chạy trong luồng riêng và có số đo thời gian riêng:

1. **Bắt âm thanh nguồn:** WASAPI loopback theo tiến trình, loại trừ chính tiến trình của ứng dụng (mục 5).
2. **Cắt câu:** phát hiện giọng nói (VAD) kèm bộ đệm vòng để cắt câu hoặc cụm từ với độ trễ thấp.
3. **Nhận diện giọng (ASR):** tự nhận ngôn ngữ hoặc khóa ngôn ngữ nguồn. Chạy trên máy.
4. **Dịch và chuẩn hóa:** dịch sang tiếng Việt theo file thuật ngữ, giữ tên riêng và mã, văn phong nhất quán. Mặc định gọi API, có công tắc dùng model chạy máy.
5. **Đọc giọng (TTS):** sinh giọng Việt, qua hàng đợi ở mục 7. Chạy trên máy.
6. **Bộ trộn âm:** hạ tiếng gốc khi giọng Việt đang phát (mục 5).
7. **Lớp phủ:** cửa sổ trong suốt, luôn ở trên cùng, nhấp xuyên qua (trừ vùng điều khiển), vẽ phụ đề trên kính lỏng.

**Mục tiêu độ trễ \[chưa xác minh\]:** phụ đề từ 0.8 đến 2.5 giây tính từ lúc câu được nói. Giọng đọc có thể cao hơn. Mỗi tầng ghi timestamp vào, ra để đo từng tầng chiếm bao nhiêu.

**Phụ đề từng phần và phụ đề chốt:** chữ đang nhận diện hiện ở độ đậm 0.6. Khi câu chốt, độ đậm lên 1.0 trong 120ms và nội dung không được nhảy vị trí. Câu dịch chỉ chốt sau khi câu gốc đã chốt.

## 5. Âm thanh: vòng lặp tiếng và ducking

Hai rủi ro này có cùng cách xử lý, và phải thử ở M0 trước khi dựng phần còn lại.

### Chống vòng lặp tiếng

- Dùng bắt loopback **theo tiến trình, loại trừ cây tiến trình của chính ứng dụng** (chế độ loại trừ PID có từ Windows 10 bản 2004). Như vậy giọng TTS của app không bao giờ quay lại ASR. Cần kiểm tra thư viện Rust được chọn hỗ trợ chế độ này đến đâu \[chưa xác minh\].
- Khi cần nghe một ứng dụng cụ thể thì bắt theo tiến trình của ứng dụng đó thay vì cả hệ thống.

### Ducking (sửa sau M0)

M0 đo được điểm bắt nằm **sau** âm lượng phiên và **trước** âm lượng chính của thiết bị. Tắt tiếng phiên thì ASR không nghe thấy gì, nên bỏ cách tự phát lại qua mixer.

- Hạ âm lượng phiên của **mọi app khác theo cùng một tỉ lệ**, rồi nhân gain nghịch trước ASR, có giới hạn đỉnh.
- duck\_db mặc định -12 dB. Preset Mute là -60 dB, không bao giờ tắt tiếng thật.
- Hạ trong 80ms khi giọng Việt bắt đầu, trả lại trong 250ms sau khi giọng ngừng.
- Ghi mức gốc xuống đĩa trước khi hạ. Tự trả lại khi thoát, sau khi chết đột ngột, và khi app nguồn mở lại.
- Người dùng kéo thanh âm lượng lúc đang hạ thì lấy mức mới của họ làm chuẩn.

**Nội dung có bảo vệ bản quyền:** một số luồng âm thanh DRM có thể bị chặn hoặc im lặng khi bắt. Phải phát hiện được (mức tín hiệu bằng 0 trong khi ứng dụng nguồn đang phát) và báo rõ trên lớp phủ. Không giả vờ đang dịch.

## 6. Quản lý VRAM trên 16GB

Không chia cứng 16GB cho mọi thứ cùng lúc. Nguyên tắc: chỉ giữ thường trú đúng thứ thời gian thực cần, còn lại nạp theo nhu cầu để chừa chỗ cho WGC, shader kính và giải mã video.

| Thành phần | Chính sách | Ngân sách mục tiêu \[chưa đo\] |
| --- | --- | --- |
| ASR | Thường trú | Cùng với TTS không quá khoảng 9GB |
| TTS | Thường trú |  |
| Model dịch chạy máy | Chỉ nạp khi công tắc bật và còn chỗ. Gỡ khỏi VRAM sau 60 giây không dùng. Tự về API nếu VRAM trống dưới khoảng 3GB | Tối đa khoảng 6GB khi đang nạp |
| Shader kính, texture WGC | Luôn dành chỗ | Giữ trống ít nhất khoảng 2GB |
| Trình phát video, hệ điều hành | Không kiểm soát được | Giữ trống ít nhất khoảng 3GB |

Các số trên là mục tiêu để đo, không phải sự thật. Đo bằng NVML ở M0, ghi vào nhật ký, rồi chỉnh. Hiển thị VRAM đang dùng trong bảng chẩn đoán của ứng dụng.

**Chống nạp rồi gỡ liên tục:** người dùng bật tắt công tắc dịch chạy máy sát nhau không được làm model bị nạp và gỡ lặp lại. Đặt thời gian chờ 20 giây sau mỗi lần gỡ trước khi cho nạp lại \[đề xuất\]. Trong thời gian chờ, dịch bằng API và hiện trạng thái trên thanh điều khiển. Không gỡ model khi đang xử lý dở một câu.

## 7. Hàng đợi TTS

Ba tham số cố định, đặt trong file cấu hình:

| Tham số | Giá trị |
| --- | --- |
| max\_age\_ms | 5000 (sửa sau M0, tính từ cuối câu gốc, tạm thời) |
| tempo\_max | 1.25 |
| drop\_policy | drop\_audio\_keep\_sub |

Cách chạy:

1. Mỗi câu dịch vào hàng đợi mang theo thời điểm câu gốc kết thúc.
2. Khi sắp đọc một câu, tính tuổi = bây giờ trừ thời điểm câu gốc kết thúc.
3. Tuổi dưới nửa ngưỡng: đọc ở tốc độ bình thường.
4. Tuổi gần 5000ms hoặc hàng đợi có từ hai câu trở lên: tăng tốc dần, tối đa 1.25x.
5. Tuổi vượt 5000ms: **bỏ phần âm thanh của câu đó, giữ phụ đề**. Phụ đề của câu bị bỏ vẫn hiện, kèm một dấu nhỏ cho thấy giọng đã bỏ qua.
6. Khi người nói im lặng thì xả hết backlog, đưa tốc độ về 1.0x trong 400ms.

Giọng đọc luôn ngừng nhanh (dưới 200ms) khi người dùng đổi chế độ hoặc bấm tắt tiếng.

## 8. Lớp phủ kính lỏng

### Cửa sổ

- Trong suốt, luôn ở trên cùng, nhấp xuyên qua mặc định. Chỉ vùng thanh điều khiển nhận chuột.
- Có bốn chế độ neo: tự do, dính vào góc cửa sổ trình phát, dính cạnh dưới màn hình, vùng người dùng chọn. Hỗ trợ nhiều màn hình và DPI lẻ (theo 17.9, làm tròn viền về lưới điểm ảnh).
- Lớp phủ tự loại chính nó khỏi ảnh chụp màn hình của WGC bằng cách đặt thuộc tính hiển thị loại trừ chụp (SetWindowDisplayAffinity), nếu không kính sẽ khúc xạ chính mình.

### Kính lấy nền từ đâu

wgpu không đọc được điểm ảnh của cửa sổ khác. Nền để khúc xạ và làm mờ phải lấy bằng Windows Graphics Capture (WGC), chỉ chụp vùng nằm sau thẻ phụ đề, kích thước nhỏ, để nhẹ GPU. Texture này là lớp L0 trong 17.1.

### Chuỗi dự phòng

| Bậc | Điều kiện | Cách vẽ |
| --- | --- | --- |
| 1. Kính đầy đủ | WGC cho ảnh thật, FPS ổn | Khúc xạ, hấp thụ, tán sắc nhẹ, caustics rất nhẹ, theo 17.3. Đây là mức 1 của 17.12 |
| 2. Mờ và scrim | WGC cho ảnh thật nhưng FPS thấp, hoặc người dùng chọn gọn | Làm mờ Gauss 16px trên texture WGC, saturate 160%, scrim theo độ sáng nền. Không khúc xạ. Đây là mức 2 của 17.12 |
| 3. Bán đặc | WGC trả khung đen liên tục (nội dung DRM), hoặc reduced-transparency, hoặc forced-colors | Nền bán đặc alpha 0.88–0.94 theo 17.9. Đây là mức 3 của 17.12 |

**Ngưỡng tự chuyển khi khung đen \[đề xuất\]:** coi là đen khi độ sáng trung bình dưới 2 trên 255 và gần như không đổi suốt 30 khung hình liên tiếp, đồng thời đầu bắt âm thanh vẫn có tín hiệu. Đạt điều kiện thì xuống thẳng bậc 3 và báo “Nội dung được bảo vệ, dùng nền đặc”. Cứ 5 giây thử chụp lại một lần. Quay lại bậc 1 hoặc 2 chỉ khi 30 khung liên tiếp có ảnh thật (chống nhấp nháy theo tinh thần hysteresis ở 17.7).

**Đường hồi phục để không kẹt ở bậc 3:** mỗi lần thử 5 giây, ứng dụng chụp liên tục 30 khung (khoảng 0.5 giây ở 60 khung mỗi giây) rồi mới kết luận. Có ảnh thật ở cả 30 khung thì lên lại bậc 1 hoặc 2 ngay, không chờ lần thử kế tiếp. Mỗi lần đổi bậc ghi vào nhật ký kèm lý do.

### Chữ và độ trong

- Thẻ phụ đề thuộc nhóm 1 (kính nổi) ở 17.10: bevel 44px, tối đa hai dòng. Chữ là lớp L4 sắc nét 1.0x, không biến dạng.
- Scrim đổi theo độ sáng nền như 17.7: đo mỗi 150–250ms, ngưỡng 0.45 và 0.55, hysteresis 0.08 và giữ 300ms.
- Thanh trượt độ trong điều chỉnh alpha nền của kính trong khoảng 17.5 (0.08 đến 0.25 ở chế độ tối), nhưng scrim và độ tương phản chữ từ 4.5:1 luôn được giữ.
- Thanh điều khiển (chế độ, ducking, độ trong, neo) thuộc nhóm 2. Núm kéo có thể dùng điều phối vận tốc theo 17.8. Thẻ phụ đề đứng yên nên không dùng điều phối vận tốc, chỉ đổi vị trí khi người dùng kéo.
- Parallax theo chuột chỉ ±4px và chỉ khi không bật giảm chuyển động.

### Nút (thêm ngày 23/12/2026)

chủ dự án chọn làm theo cách của bài https://liquidglassdesign.com/blog/liquid-glass-button, không tự sáng tạo thêm. Số nằm trong `glass.tokens.toml`, mã ở `crates/overlay`.

- Sáu phần: nền bán trong, sắc màu, viền sáng, vệt sáng mép trên, bóng, nhãn.
- Chỉ tô màu một nút chính (bật hoặc tắt dịch). Các nút khác để trung tính.
- Rê chuột thì nền đậm hơn. Nhấn thì thu còn 0.97 và bóng gọn lại. Khóa thì mờ đi, bỏ bóng, giữ hình. Chuyển trạng thái trong 160ms.
- Nền sáng thì nhãn gần đen và bỏ bóng chữ.
- Tắt trong suốt hoặc tương phản cao thì nền đặc, viền trắng. Giảm chuyển động thì không thu nhỏ.
- Nút nổi khối theo góc nhìn 3/4 (chủ dự án yêu cầu ngày 23/12/2026): mặt vát, thành bên dày 5px, vệt sáng góc trên trái, bóng sâu. Khi nhấn, mặt nút lún xuống còn đế đứng yên. Số ở `[button.depth]`; amount = 0 là bản phẳng của bài.
- Phông (sửa 23/12/2026 theo yêu cầu): phụ đề và nút dùng phông thẳng, cứng cáp. Mặc định Be Vietnam Pro, thêm Montserrat và Barlow; Segoe UI, Playfair Display, Cormorant Garamond vẫn chọn được. Tất cả đủ dấu tiếng Việt, giấy phép OFL, nằm ở `assets/fonts` (trừ Segoe UI của Windows).
- Trên nền video nhiều màu, chữ trắng của nút có chỗ chỉ đạt 3,6:1. Thanh điều khiển phải có scrim để đạt 4,5:1, làm ở M4.
- Không đặt kính trên kính: khi nút nằm trong thanh điều khiển thì chỉ thanh làm mờ nền.

### Token

Dùng đúng bộ token --lg-\* ở 17.13, đặt trong một file tokens (ví dụ TOML) đọc lúc khởi động. Không ghi cứng số trong mã vẽ.

## 9. Điều khiển và phím tắt

| Hành động | Mặc định \[đề xuất\] |
| --- | --- |
| Chỉ phụ đề | Ctrl+Alt+1 |
| Phụ đề và giọng | Ctrl+Alt+2 |
| Tắt tiếng gốc | Ctrl+Alt+3 |
| Bật hoặc tắt dịch | Ctrl+Alt+D |
| Đổi ducking giữa -12 dB và Mute | Ctrl+Alt+M |

Các phím này gán toàn cục, đổi được trong cài đặt, và kiểm tra trùng với phím của ứng dụng khác. Chế độ hiện tại luôn thấy được trên thanh điều khiển.

## 10. Tiếng Việt và thuật ngữ

- Mỗi lĩnh vực (lập trình, tài chính, game, y khoa...) có một file thuật ngữ riêng, mỗi dòng gồm: từ gốc, cách dịch, ghi chú (giữ nguyên hay không). Người dùng bật hoặc tắt từng file.
- Tên riêng, mã, lệnh, tên sản phẩm giữ nguyên trừ khi file thuật ngữ nói khác.
- Xử lý từ đồng âm và thành ngữ theo ngữ cảnh câu, không dịch từng từ.
- Giọng đọc chuẩn hóa số, ngày, đơn vị trước khi đọc.
- Chất lượng giọng Việt của model TTS chưa được đánh giá: chọn model sau khi nghe thử ở M0 \[chưa xác minh\].

## 11. Cách chia mã

Gợi ý bố cục workspace, mỗi crate một việc: audio-capture, vad, asr, translate, tts, mixer, overlay (winit, wgpu, egui), glass-tokens. Các tầng nói chuyện với nhau bằng hàng đợi có giới hạn, mỗi tầng đo thời gian vào và ra. Một crate cấu hình đọc file token và file thuật ngữ. Không crate nào gọi thẳng nhau ngoài giao diện đã định.

Chọn cụ thể thư viện và model sau M0, dựa trên số đo, không chọn trước.

## 12. Thứ tự làm

| Mốc | Nội dung | Xong khi |
| --- | --- | --- |
| M0 | Phép thử kỹ thuật: bắt âm theo tiến trình và loại trừ PID, điểm bắt trước hay sau âm lượng (mục 5), WGC cho vùng nhỏ và đo FPS, đo VRAM bằng NVML, nghe thử giọng Việt | Có bảng số liệu và quyết định cách dựng ducking |
| M1 | Bắt âm, VAD, ASR, phụ đề từng phần và chốt, lớp phủ trong suốt nhấp xuyên qua | Xem video ngoại ngữ thấy phụ đề gốc đúng và kịp |
| M2 | Dịch, file thuật ngữ, công tắc API hoặc máy | Phụ đề tiếng Việt chuẩn hóa |
| M3 | TTS, hàng đợi, mixer và ducking | Giọng Việt phát song song, không vòng lặp tiếng |
| M4 | Kính lỏng bậc 1 và 2 với WGC | Phụ đề trên kính, chữ luôn rõ |
| M5 | Chuỗi dự phòng DRM, nhiều màn hình, DPI lẻ, giảm chuyển động | Qua toàn bộ mục 13 |

**M0 (sửa sau M0).** Kết quả và phần còn thiếu nằm ở `m0/KET-QUA-M0.md`.

## 13. Nghiệm thu

- **Không vòng lặp tiếng:** để ứng dụng đọc một câu khi nguồn im lặng. ASR không nhận được gì, không sinh câu dịch nào.
- **ASR nhận âm thô:** hạ ducking xuống -12 dB rồi Mute, tỉ lệ nhận diện đúng không giảm so với lúc không ducking (sai lệch không quá một ngưỡng đặt trước ở M0).
- **Độ trễ:** phụ đề trong khoảng 0.8 đến 2.5 giây ở điều kiện bình thường. Ghi số đo thật.
- **Nói liên tục hai phút:** giọng không tụt xa hơn 5000ms so với cuối câu gốc, câu bị bỏ âm thanh vẫn có đủ phụ đề.
- **VRAM:** bật công tắc dịch chạy máy rồi tắt thì VRAM trở về mức trước sau 60 giây. Không bao giờ để ASR hoặc TTS bị gỡ.
- **DRM:** phát nội dung có bảo vệ, lớp phủ xuống bậc 3 trong chưa đến 2 giây và có thông báo. Phát lại nội dung thường thì lên lại bậc cũ.
- **Kính:** qua ba kịch bản ảnh xấu nhất và video hai tốc độ ở 17.16. Chữ từ 4.5:1 trên khung hình xấu nhất. DPI 1.25x, 1.5x, 2.75x không đứt viền.
- **Điều khiển:** ba chế độ đổi tức thì, giọng ngừng dưới 200ms khi tắt tiếng.
- **Dự phòng trợ năng:** reduced-motion, reduced-transparency, forced-colors đều dùng được.

## 14. Chưa xác minh

(sửa sau M0) Ba mục đầu đã có câu trả lời trong `m0/KET-QUA-M0.md`:

1. Vị trí điểm bắt của WASAPI loopback theo tiến trình (loại trừ PID) so với điều khiển âm lượng của Windows.
2. Độ trễ hình và tiếng thực tế khi ứng dụng tự phát lại âm nguồn qua mixer.
3. Tỉ lệ lỗi của ASR (WER hoặc CER) khi bật nhánh dự phòng Mute ở -18 dB, trên cả bốn loại âm thanh ở mục 5.

Các điểm còn lại chưa xác minh:

- Điểm bắt loopback theo tiến trình nằm trước hay sau âm lượng phiên.
- Độ trễ cộng thêm khi ứng dụng tự phát lại âm nguồn qua mixer.
- Thư viện Rust nào hỗ trợ đủ chế độ loại trừ tiến trình.
- Con số VRAM thực của ASR, TTS và model dịch chạy máy.
- Chất lượng giọng Việt của model TTS.
- Chi phí GPU của WGC cho vùng nhỏ khi video đang giải mã nặng.
- Hành vi của luồng âm thanh DRM khi bắt.

## Bổ sung khi hoàn thiện bản dùng hằng ngày (23/12/2026)
- Nút Máy tính/Micro. Micro hai chiều: tiếng nước ngoài sang tiếng Việt, tiếng Việt sang tiếng khác và phát qua loa máy. Lúc app đang đọc thì không nghe micro; mẩu tiếng bị cắt vì lý do này (dưới 1,5 giây hoặc không chắc ngôn ngữ) bị bỏ.
- Tùy chọn bung ra: kiểu nút, phông chữ, giọng đọc, ngôn ngữ trả lời, nền Kính/Đặc. Phụ đề kéo thả và phóng to thu nhỏ, chữ đổi cỡ theo.
- Phụ đề ngắt theo ý (`workers/subtitle.py`): không tách từ ghép, không để dòng kết thúc lửng, tối đa hai dòng mỗi lần.
- `terminology/*.tsv`: từ gốc, cách dịch, ghi chú. Thêm `_` vào đầu tên file để tắt. Đọc lại khi mở app.
- Tiến trình canh (`--guard`) trả âm lượng khi app chết đột ngột. Chỉ cho chạy một bản.
- Lớp phủ bị loại khỏi ảnh chụp và chia sẻ màn hình vì nền kính phải đọc màn hình thật.
- Chưa làm: bộ cài cho máy khác. Bản hiện tại cần Python, model và Ollama đã có trên máy này.
- Núm xoay nền phụ đề (trước là thanh trượt) từ -100 (tối đặc) qua 0 (kính trong, mặc định) đến +100 (sáng đặc), thay bản 0–100%. Đảo cặp màu chữ và nền khi vượt ±15 sang phía bên kia. Khấc hút ở -100, 0, +100. Hai đầu tắt mờ và tắt đọc màn hình. Gần 0 chữ có viền. Giá trị trong `[veil]` của `glass.tokens.toml`; lưu `tone`, `light` trong `data/user_prefs.toml`. Kiểm thử: `m0/test_veil.py`.
- Bảng tùy chọn "bàn chỉnh âm" (duyệt 23/12/2026): ba núm giọng Việt, tiếng gốc khi đọc, nền phụ đề; ba trang giọng đọc, phông chữ, màu và ngôn ngữ. Mọi nút là chữ nhật bo tròn trên nhiều lớp kính, không dùng viên thuốc. Tiếng gốc: tự động -12 dB (còn 25%), hoặc tự chỉnh 0–100%, đổi là nghe thử ngay 1,5 giây.

## Bổ sung: dịch từng vế, đa giọng và chế độ Đang đọc (23/12/2026, đã duyệt)

**Hai chế độ.** `ModeController` (`crates/app/src/mode.rs`) giữ một trong hai: Đang nghe hoặc Đang đọc. Đổi bằng nút trên thanh hoặc `Ctrl+Alt+R`. Sang Đang đọc thì nghe và đọc dừng ngay; sau 60 giây phần nghe trả bộ nhớ. Quay lại thì phần nghe tiếp tục như trước.

**Đang nghe.**
- Dịch từng vế: `workers/clause.py` quyết định chỗ cắt (dấu câu, dấu phẩy, từ nối), khi vế đó đã được nghe giống nhau hai lần hoặc người nói đã đi tiếp ba từ. Vế đã đọc thì không sửa lại. Điều này thay quy tắc "chỉ dịch khi câu gốc đã chốt" ở mục 4.
- Người nói: `workers/diar.py` chạy Nemotron 3 Diarization trên CPU, tối đa 8 người, tự đếm lại sau 90 giây im lặng. Máy bận thì nó gộp bước để theo kịp, trễ quá 10 giây thì bỏ một đoạn, không bao giờ tự tắt. Lớp `People` chấm từng vế là nam hay nữ (cao độ và 13 hệ số âm sắc), cộng dồn theo người, và tách ra khi model gộp một nam một nữ vào một số.
- Khóa giọng: `tts::Cast`. Mỗi người giữ một giọng cho cả buổi, hai người thì hai giọng. Chỉ đổi khi đã chắc chắn giọng đó sai nam nữ; hết giọng thì dùng lại giọng của người im lâu nhất. Đo bằng `m0/speech/voice_lock_test.py`. Mỗi người giữ một giọng đúng giới tính, giọng đang chọn dành cho người đầu tiên hợp giới tính. Tắt bằng ô "Tự khớp" ở trang Giọng đọc.
- Chọn model: `tier()` trong `workers/mt.py`. Từ 11 GB bộ nhớ card dùng Gemma 4 12B, dưới mức đó dùng Index-Translate 2B; dưới 5 GB dùng thêm Whisper small. Nếu bản lớn dịch chậm hơn 0,9 giây mỗi vế thì lần mở sau tự xuống bản nhỏ.
- Bắt kịp: giọng tăng tốc từ lúc trễ 1,5 giây, giọng đọc chậm được tăng trước, trần vẫn 1,25 lần. Các vế đang chờ của cùng một người được đọc liền.

**Đang đọc** (chỉ Windows).
- `crates/lens` đọc chữ bằng bộ nhận chữ của Windows, gom dòng thành khối, phân loại tiêu đề, đoạn, danh sách, ô bảng, chú thích, và chờ kính đứng yên 250 ms.
- `workers/lens.py` dịch từng khối và kiểm tra không mất số liệu. Bản dịch được nhớ theo nội dung, cuộn lại là hiện ngay.
- Ba kiểu hiện: Đè dịch, Song ngữ, Gốc. Tạm dừng, Đọc, Trọn đoạn (lấy hết đoạn văn chạy quá mép kính), Bỏ menu.
- Giới hạn: Windows chỉ đọc được ngôn ngữ đã cài trong Cài đặt và không có tiếng Việt, nên chưa dịch được chiều Việt sang tiếng khác. Chữ Việt bị đọc sai thì app bỏ qua.

**Số đo** ở `m0/KET-QUA-TOC-DO.md`, cách thử ở `docs/THU-NHANH.md`.

**Nhấn từ quan trọng** (chốt 23/12/2026, đã làm trên Windows). Chữ đậm và đổi màu, không tô bút dạ, dùng cho cả hai chế độ và theo cùng núm Nền phụ đề.

| Nền | Chữ thường | Thực thể, thuật ngữ | Số liệu, cảnh báo, kết luận |
|---|---|---|---|
| Phía tối | `#F3F5F8` | `#60A5FA` | `#FBBF24` |
| Phía sáng | `#15181E` | `#1D4ED8` | `#B45309` |

- Phía tối hay sáng theo quy tắc đổi màu ±15 đang có (`light_at`). Màu nền giữ theo `[veil]` (`#0C181D` và `#F6F7F4`), gần trùng cặp `#0E1116` và `#FAF8F5` chủ dự án nêu.
- Độ đậm 700 đến 800. Phông không có độ đậm đó thì dùng mức đậm nhất cộng viền nét 0,35 đến 0,5 px cùng màu, không kéo giãn chữ.
- Viền bóng ngược sáng quanh chữ là bắt buộc ở kính trong. Với từ nhấn, viền phải giữ lâu hơn chữ thường, tới khoảng ±95 thay vì ±55: tính trên trang trắng sau nền tối, `#60A5FA` chỉ đạt 4,5:1 khi nền che 85%; trên trang đen sau nền sáng, `#1D4ED8` cần 86% và `#B45309` cần gần như đặc hẳn (4,7:1 ở +100).
- Đang nghe: tối đa 1 đến 2 cụm mỗi vế (tên riêng, số liệu, từ phủ định hoặc chốt ý), không nhấn cả vế. Nút **Nhấn từ** trên thanh nút mở dải 7 kiểu (không có Theo chuột và Dải ý chính) cùng Số, Tên, Ý; lựa chọn riêng với Đang đọc. Ý chính do Gemma 12B đánh dấu ngay khi dịch, thêm khoảng 0,05 giây mỗi vế (trung vị 284 lên 330 ms, 20 vế, một lần chạy); model nhỏ thì chỉ nhấn từ phủ định. Số viết bằng chữ cũng được nhấn.
- Đang đọc: chỉ số liệu, tên riêng, định nghĩa chính. Có nút bật tắt.
- Đánh dấu để tra lại sau này, nếu cần, là tính năng ghi chú riêng, không thuộc kiểu nhấn này.
- (sửa 23/12/2026, 15:54) Đang đọc có dải nút dưới kính để đổi nhanh cách trình bày, theo yêu cầu của chủ dự án; hình dáng theo mẫu 5. Đậm và đổi màu là mặc định, lựa chọn được nhớ.
  - Ba kiểu gốc: đậm và đổi màu, tô bút dạ, không nhấn.
  - Đèn rọi: thân bài dịu đi, từ quan trọng nổi. Chuyển sắc: màu chuyển dần trong từ. Phát sáng: quầng sáng cùng màu. Đọc lướt: đậm nửa đầu mỗi tiếng. Theo chuột: đoạn dưới con trỏ rõ, phần khác dịu. Dải ý chính: gom tối đa 5 cụm thành một dải ở đáy kính, bấm vào cụm thì từ đó nhún trong bài.
  - Chữ dịu vẫn phải từ 4,5:1 so với nền.
  - Ba nút Số, Tên, Ý bật tắt riêng số liệu, tên riêng, ý chính; ý chính mặc định tắt.

**Nút Đọc** (23/12/2026). Ở Đang đọc, nút này đọc thành tiếng các đoạn đang nằm trong kính, từ trên xuống, mỗi đoạn ngay khi dịch xong. Cuộn trang thì đọc tiếp phần mới. Bấm lần nữa để dừng, hết trang thì tự dừng. Ô bảng không đọc.

**Ngôn ngữ giao diện** (23/12/2026). Nút và thông báo có 11 thứ tiếng: Việt (mặc định), Anh, Trung, Hindi, Tây Ban Nha, Ả Rập, Pháp, Bồ Đào Nha, Nga, Nhật, Hàn. Đổi ở Tùy chọn, trang Ngôn ngữ, có hiệu lực ngay và được nhớ. Bảng chữ ở `crates/app/src/i18n.rs`; mã vẫn viết bằng tiếng Việt, bài kiểm tra báo lỗi nếu quên dịch một chữ. Nội dung dịch và giọng đọc vẫn là tiếng Việt. Chưa làm: hướng phải sang trái cho tiếng Ả Rập, thông báo lỗi chi tiết của Windows khi thiếu giọng.
