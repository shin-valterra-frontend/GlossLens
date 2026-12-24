# Changelog

## Chưa phát hành

- Thêm "Giọng của tôi": đọc tiếng Anh bằng giọng của chính bạn (từ một mẫu giọng trên máy bạn). Mặc định tắt; khi bật mới khởi động worker riêng, chỉ dùng tiếng Anh, khi lỗi thì quay về giọng thường. Mẫu giọng và worker không đi kèm bản phát hành.
- Chỉ dịch và đọc tiếng nguồn trong danh sách: Việt, Anh, Trung, Đức, Nhật, Pháp, Hàn. Ngôn ngữ khác được bỏ qua: không dịch, không đọc, không phủ nền; khối đang đọc giữ chữ gốc. Nghe dùng mã ngôn ngữ của whisper; Đang đọc nhờ model dịch đoán mã ngôn ngữ, không có với model Index.
- Nội dung dịch và giọng đọc vẫn là tiếng Việt: danh sách trên chỉ áp dụng cho tiếng nguồn.
- Nút bật tắt (Nghe/Đọc, Nhấn từ, Bỏ menu): bật thì xanh sáng, tắt thì tím đỏ.
- Nút Trọn đoạn bị bỏ: đoạn văn đang đọc luôn được lấy trọn, kể cả phần chạy quá mép kính.
- Chọn một ngôn ngữ thì giao diện, phụ đề và giọng đọc đều chuyển sang ngôn ngữ đó; tiếng nguồn đã đúng ngôn ngữ đó thì không dịch, không đọc lại.
- Thêm giao diện và giọng đọc tiếng Đức. Giọng tiếng Trung, Đức, Nhật, Hàn, Pháp cần gói giọng Windows; máy thiếu giọng sẽ được báo, không đọc.

## 0.1.0, 23 December 2026

First public version, for Windows 11 with an NVIDIA card.

- Live Vietnamese subtitles on a glass card for any sound the PC plays, translated clause by clause.
- 12 Vietnamese voices, one per speaker, of the right gender and kept for the whole session; other apps get quieter while the voice reads.
- Reading mode: Vietnamese in place of the original text on the page, with nine ways to emphasise words, and reading aloud.
- Live subtitles emphasise figures, names and key ideas too: button "Nhấn từ", seven ways, and a switch for each.
- Two-way microphone mode.
- Panel with three knobs for the voice, the original sound and the subtitle background; six colours, six fonts.
- Interface in 11 languages.
- A smaller translator is picked for cards with less than 11 GB of memory.

In testing: Macs with an Apple chip. The app hears the computer's sound on virtual Macs; the full chain has not been proven on a real one.
