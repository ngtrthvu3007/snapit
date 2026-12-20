---
description: "Mỗi phiên bản Snapit có gì mới, kèm link tải."
---

# Có gì mới

Mọi phiên bản đều tải được ở [trang Releases](https://github.com/ngtrthvu3007/snapit/releases). Muốn biết ngay khi có bản mới thì thêm [link RSS này](https://github.com/ngtrthvu3007/snapit/releases.atom) vào app đọc tin (RSS reader) của bạn.

## 1.0.1-beta.3 · 20/12/2026

- Trên Wayland, nếu câu hỏi "cho phép chụp màn hình không?" không được trả lời, sau 30 giây Snapit sẽ thôi đợi và báo cho bạn biết. Trước đây Snapit cứ đợi mãi, bấm phím chụp bao nhiêu lần cũng không ăn cho tới khi mở lại app.
- Nếu Snapit đang chạy mà bị đứng, mở Snapit lần nữa (hay bấm phím chụp trên Wayland) giờ sẽ tự thôi sau 20 giây, thay vì mỗi lần bấm lại để thêm một process bị kẹt.
- Snapit có icon riêng (hình vòng tròn giống trên trang web) ở thanh menu, danh sách app và Dock, thay cho icon tạm trước đây.
- Trên Linux, Snapit giờ nằm chung nhóm với các app tiện ích khác (Utilities / Accessories) trong menu ứng dụng, dễ tìm hơn.

## 1.0.1-beta.2 · 20/12/2026

- Bấm <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>A</kbd> là chọn được cả màn hình.
- Thêm **Copy screen** trong biểu tượng Snapit (trên Linux còn dùng được lệnh `snapit --capture-screen`): chụp nguyên màn hình, copy sẵn và lưu vào Pictures, không cần khoanh vùng.
- Mỗi lần copy xong sẽ có thông báo nhỏ, và nếu dùng Copy screen thì thông báo cho bạn biết file nằm ở đâu.
- An toàn hơn: file tải về có kèm `SHA256SUMS` để bạn tự kiểm tra, và trên Mac không chương trình nào khác bắt Snapit chụp màn hình được nữa. Chi tiết ở trang [Bảo mật](./security.md#review-december-2026).
- Cập nhật các thư viện mà Snapit dùng.

## 1.0.1-beta.1 · 19/12/2026

Bản beta công khai đầu tiên.

- Bấm một phím là màn hình đứng lại: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> trên Mac, <kbd>PrintScreen</kbd> trên Linux, hoặc phím bạn tự chọn trong biểu tượng Snapit.
- Khoanh vùng cần chụp, dời đi hay chỉnh to nhỏ tuỳ ý.
- Vẽ bằng bút, đường thẳng, mũi tên, khung, bút tô sáng và gõ chữ, có 8 màu sẵn hoặc tự chọn màu. Vẽ sai thì hoàn tác.
- Copy bằng <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd>, lưu ảnh bằng <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, ảnh nét y như màn hình.
- Tự bật khi mở máy. Trên [Wayland](./install.md#setting-the-capture-key-on-wayland) thì bạn tự tạo phím tắt chạy `snapit --capture`.
- Có file `.dmg` cho Mac (macOS 13 trở lên), `.deb` và `.AppImage` cho Linux.
