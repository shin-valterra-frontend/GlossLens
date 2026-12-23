# GlossLens

Đọc `docs/BAN-GIAO.md` trước khi làm bất cứ việc gì: ngữ cảnh, việc đang dở, điều chưa chốt và điều đã chốt. Đặc tả đầy đủ ở `DAC-TA.md`.

- Trả lời chủ dự án bằng tiếng Việt, ngắn, kết quả trước. Câu quan trọng gắn nhãn [Certain], [Likely] hoặc [Guessing].
- Việc nhỏ, sửa lại được thì tự quyết. Giao diện mới, tải file lớn, xóa dữ liệu thì hỏi trước.
- Repo công khai: không đưa email, tên thật, đường dẫn máy cá nhân hay khóa vào commit.
- Trước khi đẩy thay đổi mà người dùng nhìn thấy, soát lại phần giới thiệu theo mục "Trang giới thiệu trên GitHub" bên dưới.
- Cập nhật `docs/BAN-GIAO.md` mỗi khi một mục trong đó đổi trạng thái.

## Trang giới thiệu trên GitHub

Trước khi đẩy lên GitHub hoặc sửa README, chạy /github-trinh-bay-ma-nguon và làm theo skill.

- Dự án: GlossLens, app Windows 11 dịch tiếng nước ngoài sang phụ đề và giọng đọc tiếng Việt ngay trên máy. Bản cho Mac đang thử.
- Người dùng chính: người Việt xem video, livestream và họp bằng tiếng nước ngoài. Người dùng phụ: đọc báo nước ngoài; nói chuyện hai chiều qua micro.
- Sản phẩm người ta đang dùng thay: phụ đề trực tiếp của Windows (Live Captions), LiveCaptions Translator.

- `README.md` tiếng Anh và `README.vi.md` tiếng Việt cùng nội dung, cùng thứ tự; sửa một bản thì sửa cả bản kia.
- Số đo phải kèm máy đo, bài thử, số lần chạy. Chưa đo thật thì ghi rõ là chưa đo, không điền số đoán.
- Giữ đủ: cách tự kiểm chứng riêng tư, giới hạn đã biết, giấy phép từng model, đạo đức và sự đồng ý về giọng đọc.
- Thông tin về sản phẩm khác lấy từ trang chính thức của họ, ghi tháng kiểm tra.
- Đổi giao diện thì dựng lại hình: `tools/make_demo.py` (chạy cả `vi` và `en`), `m0/test_look.py` rồi `tools/make_reading.py`. Hình nào cũng có mô tả thay thế.
- Đổi mã chạy trên Windows thì chạy `tools/build_public.sh`, và thêm dòng vào `CHANGELOG.md`.
- Danh sách soát: [docs/CHECKLIST-MEDIA.md](docs/CHECKLIST-MEDIA.md), [docs/CHECKLIST-RELEASE.md](docs/CHECKLIST-RELEASE.md).
