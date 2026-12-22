---
description: "Mỗi phiên bản Snapit có gì mới, kèm link tải."
---

# Có gì mới

Mọi phiên bản đều tải được ở [trang Releases](https://github.com/ngtrthvu3007/snapit/releases). Muốn biết ngay khi có bản mới thì thêm [link RSS này](https://github.com/ngtrthvu3007/snapit/releases.atom) vào app đọc tin (RSS reader) của bạn.

## 1.0.1-beta.5 · 22/12/2026

- Trên Wayland để 125% hay 150%, Snapit giờ chụp đủ cả màn hình. Trước đây có khi bị mất một phần.
- Cắm hai màn hình để cỡ khác nhau (ví dụ 100% và 150%) thì ảnh của mỗi màn vẫn đúng kích thước thật, không còn bị to ra.
- Dùng nhiều màn hình trên Wayland thì màn hình chỉ chớp một lần, không còn mỗi màn chớp một lần.
- Trên GNOME, Snapit cài bằng file `.deb` giờ sẽ hỏi "cho phép chụp màn hình không?" khi cần, thay vì báo lỗi "Cannot find required wayland protocol".
- Bấm chuột phải không còn hiện menu có thể làm mất hình đang vẽ, và kéo chuột không còn bị dính theo chuột mãi.
- Gõ bằng bộ gõ (tiếng Nhật, tiếng Trung, tiếng Việt…): Enter và Esc dùng để chọn hoặc bỏ chữ gợi ý, không còn làm đóng ô gõ chữ.
- Đổi màu lúc đang gõ chữ thì chữ đang gõ cũng đổi màu theo.
- Mỗi lần chỉ khoanh được trong một màn hình; giờ có ghi trong [Cách dùng](./usage.md#capture).

## 1.0.1-beta.4 · 20/12/2026

- Chọn được nơi lưu ảnh: bấm biểu tượng Snapit → **Save folder…**. Cả Save lẫn Copy screen đều lưu vào đó.
- Snapit đang chạy mà mở lại lần nữa thì hiện cửa sổ cài đặt nhỏ: thư mục lưu ảnh, phím chụp và tự bật khi mở máy.

## 1.0.1-beta.3 · 20/12/2026

Bản beta công khai đầu tiên.

- Bấm một phím là màn hình đứng lại: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> trên Mac, <kbd>PrintScreen</kbd> trên Linux, hoặc phím bạn tự chọn trong biểu tượng Snapit.
- Khoanh vùng cần chụp, dời đi hay chỉnh to nhỏ tuỳ ý. Bấm <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>A</kbd> là chọn cả màn hình.
- Vẽ bằng bút, đường thẳng, mũi tên, khung, bút tô sáng và gõ chữ, có 8 màu sẵn hoặc tự chọn màu. Vẽ sai thì hoàn tác.
- Copy bằng <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd>, lưu ảnh bằng <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, ảnh nét y như màn hình. Copy xong sẽ có thông báo nhỏ.
- **Copy screen** trong biểu tượng Snapit (trên Linux còn dùng được lệnh `snapit --capture-screen`): chụp nguyên màn hình, copy sẵn và lưu vào Pictures, không cần khoanh vùng. Thông báo sẽ cho bạn biết file nằm ở đâu.
- Tự bật khi mở máy. Trên [Wayland](./install.md#setting-the-capture-key-on-wayland) thì bạn tự tạo phím tắt chạy `snapit --capture`.
- Trên Wayland, nếu câu hỏi "cho phép chụp màn hình không?" không ai trả lời thì sau 30 giây Snapit thôi đợi và báo cho bạn. Còn nếu Snapit đang bị đứng, mở lại lần nữa sẽ tự thôi sau 20 giây chứ không kẹt theo.
- Có file `.dmg` cho Mac (macOS 13 trở lên), `.deb` và `.AppImage` cho Linux, kèm `SHA256SUMS` để bạn [tự kiểm tra](./install.md#check-the-download-optional). Trên Linux, Snapit nằm chung nhóm Tiện ích (Utilities / Accessories) trong menu ứng dụng.
- Đã rà soát bảo mật trước khi ra: trên Mac không chương trình nào khác bắt Snapit chụp màn hình được. Chi tiết ở trang [Bảo mật](./security.md#review-december-2026).
