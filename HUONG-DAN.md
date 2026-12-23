# Trợ lý Balatro (bản tiếng Việt)

*English: see [README.md](README.md).*

App đọc ván Balatro bạn đang chơi và khuyên nước đi: đánh hay bỏ lá nào, xếp joker thế nào, mua gì
trong cửa hàng, có nên bỏ qua Thử Thách không. Fork từ
[Timo425/balatro-advisor](https://github.com/Timo425/balatro-advisor) (giấy phép MIT).

## Cài và mở

Cần [Rust](https://rustup.rs). Build một lần:

```powershell
cargo build --release
```

Tạo shortcut "Trợ lý Balatro" trên Desktop:

```powershell
powershell -ExecutionPolicy Bypass -File tools\tao-shortcut.ps1
```

Sau đó mở shortcut, rồi chơi như bình thường. Đóng cửa sổ thì app tự tắt sau khoảng 20 giây.

Cửa sổ nhỏ luôn nằm trên game và chỉ hiện việc cần làm ngay: đánh hay bỏ lá nào, mua gì, đánh hay bỏ
qua. Kéo nó đến góc nào không che bài là được. Trong lúc tính lại, nó hiện "Đang tính…".

Dưới lời khuyên chính là:

- **Thẻ đang giữ** (Tarot, Hành Tinh, Bóng Ma): dùng ngay lên lá nào, hay giữ lại đến lúc nào.
- **Lối chơi**: dàn joker đang hợp với kiểu bài nào, nên giữ lá nào, tìm mua gì, và joker nào thì đáng để đổi hướng.

## Tốc độ và độ nặng máy

- Câu trả lời đầu có sau khoảng 2–3 giây. Trong cửa hàng, app xem thêm các gói và đổi mới rồi chốt sau khoảng
  4–8 giây, nên lời khuyên đầu có thể đổi khi còn dòng "Đang xem thêm…".
- Lúc đánh bài, ở màn hình nhỏ app chỉ tính nước đi rồi nghỉ. Các bảng trong **Chi tiết** (joker nên tìm, triển vọng
  từng lối chơi) tốn thêm nhiều lần như vậy, nên chỉ tính khi bạn mở phần đó. Trước Trùm mà không có gì để chọn cũng vậy.
- Khi tính, app dùng tối đa một nửa số luồng của CPU, ở mức ưu tiên thấp hơn game, và gần như không dùng CPU
  khi không có gì mới. Để mở **Chi tiết** suốt thì tốn CPU hơn để màn hình nhỏ.

Bấm **Chi tiết** để xem toàn bộ số liệu trong cửa sổ lớn, **Thu gọn** để quay lại. Nút
**English / Tiếng Việt** nằm trong phần chi tiết.

## Dữ liệu lấy từ đâu

| Dữ liệu | Nguồn |
| --- | --- |
| Ván đang chơi (bài, joker, tiền, cửa hàng) | `%APPDATA%\Balatro\<profile>\save.jkr`, file save game tự ghi |
| Sticker, tiến độ | `profile.jkr`, `meta.jkr` cùng thư mục |
| Tên và mô tả thẻ | file ngôn ngữ trong `Balatro.exe` trên máy bạn, kể cả bản việt hoá |
| Chỉ số joker, lá bài, boss | `data/` trong repo |

App chỉ đọc file của game, không sửa, và không gửi gì ra ngoài: trang chạy ở `127.0.0.1:7777`.

## Khi nào lời khuyên bị trễ

Game tự lưu sau mỗi lần đánh hoặc bỏ bài, khi vào cửa hàng, khi đổi mới cửa hàng và lúc chọn Thử Thách,
nên lời khuyên theo kịp từng lượt. Hai chỗ game không lưu:

- Mua bán trong cửa hàng: mua xong thì bấm **Đã mua, tiếp theo?** để xem bước kế.
- Các lá trong gói vừa mở: app không thấy nên không khuyên được.

Muốn cập nhật tức thời (2 lần mỗi giây) thì cài thêm mod:

1. Tải `lovely-x86_64-pc-windows-msvc.zip` của [Lovely](https://github.com/ethangreen-dev/lovely-injector/releases), chép `winmm.dll` vào thư mục game.
2. Chép `mod\advisor-live` vào `%APPDATA%\Balatro\Mods\`.
3. Tắt hẳn game rồi mở lại.

Gỡ mod: xoá `winmm.dll` trong thư mục game. Nếu Steam cập nhật game làm game không mở được, cũng xoá file này trước.

## Phần tiếng Việt

`crates/cli/src/vi.js` dịch lớp hiển thị; phần tính toán giữ nguyên tiếng Anh để còn lấy được bản cập
nhật từ repo gốc. Câu nào chưa có bản dịch sẽ hiện tiếng Anh.
