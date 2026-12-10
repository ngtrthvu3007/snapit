# Trạng thái Snapit v1.0.0

Cập nhật ngày 10/12/2026. Snapit đã có bộ cài Linux để thử nghiệm. Vẫn cần xác nhận focus trên Wayland mặc định và chạy thử bộ cài macOS trước khi phát hành công khai.

## Bản sửa sau tag v1.0.0

- Khi nhập tên `foo`, Snapit chỉ tạo `foo.png` nếu file đó chưa tồn tại. Để thay file có sẵn, chọn đầy đủ tên `foo.png` và xác nhận trong hộp thoại lưu.
- Copy và Save dùng chung khóa ở backend để các overlay trên nhiều màn hình không xuất ảnh đồng thời.
- Đã có test hồi quy kiểm tra file cũ giữ nguyên và khóa có thể dùng lại sau khi lệnh kết thúc.

## Kết quả kiểm tra

| Hạng mục | Kết quả |
| --- | --- |
| Kiểm thử tự động | 25/25 test TypeScript và 17/17 test Rust pass. Build frontend pass. |
| Chụp trên Wayland mặc định | Bản test chụp được một màn hình trên GNOME Wayland. |
| Lưu trùng tên qua XWayland | File có sẵn giữ nguyên từng byte. Overlay hiện lại sau khi lưu bị từ chối. |
| Clipboard qua XWayland | Đọc được PNG 500×320 từ clipboard Wayland sau khi overlay đóng. |
| Focus qua XWayland | Hộp thoại Save cần được đưa lên focus thủ công trong bài test. Lần chụp tiếp theo mở overlay nhưng overlay chưa tự nhận focus. |
| Bộ cài Linux amd64 | Build `.deb` và `.AppImage` từ code đã sửa trên Ubuntu 26.04. APT mô phỏng cài `.deb` thành công. Binary từ `.deb` và AppImage đều khởi chạy trong phiên cô lập. AppImage dùng chế độ giải nén rồi chạy. Phiên D-Bus cô lập chưa xác minh được icon tray. |
| Bộ cài macOS | Chưa cài và chạy thử `.dmg` universal chứa các bản sửa. |

## Trước khi phát hành

- Thử trên Wayland mặc định xem Save có tự nhận bàn phím và overlay của lần chụp tiếp theo có nhận thao tác ngay. Thử Copy/Save với hai màn hình nếu có.
- Build bộ cài từ commit đã sửa trên runner Ubuntu 24.04 và macOS. Cài thử bộ cài và đi hết luồng chụp, chọn vùng, vẽ, copy sang app khác, lưu PNG và chụp lại. Trên macOS, kiểm tra cả bước mở app lần đầu và cấp quyền Screen Recording.
- Đối chiếu [checklist test tay](./testing.md) trước khi publish.

Tag `v1.0.0` đang trỏ tới commit `3bdfd2a`. Hai job Ubuntu 24.04 và macOS đều pass. Draft đã có `.deb`, `.AppImage` và `.dmg` universal từ commit đó. Các file này được build trước bản sửa chống ghi đè và khóa Copy/Save. Nhánh `release/v1.0.0` chứa hai bản sửa và tài liệu này. [GitHub Actions](https://github.com/ngtrthvu3007/snapit/actions/runs/48587346352) · [Draft release](https://github.com/ngtrthvu3007/snapit/releases/tag/untagged-8b91a939fdc2be611830)
