---
description: "Snapit bị lỗi? Bấm phím chụp không ăn, Wayland không hiện, không thấy thông báo, lỗi quyền trên Mac và cách xử lý."
---

# Sửa lỗi

Một vài mục bên dưới chỉ dành cho máy Linux dùng **Wayland**, loại hệ thống hiển thị mà đa số máy Linux bây giờ đang dùng. [Wayland là gì?](./install.md#setting-the-capture-key-on-wayland)

## Bấm phím chụp mà chẳng thấy gì {#pressing-the-capture-key-does-nothing}

Trước tiên xem biểu tượng Snapit có trên thanh menu (hay thanh trên cùng) không. Không thấy thì nghĩa là Snapit đang tắt, bạn mở lại là được. Nếu dùng Wayland thì kiểm tra lại phím tắt trong mục **Custom Shortcuts** (xem phần [Cài đặt](./install.md#setting-the-capture-key-on-wayland)).

## Snapit bị đứng, bấm gì cũng không ăn {#snapit-stopped-responding}

Biểu tượng vẫn còn đó, nhưng bấm phím chụp hay bấm vào menu đều không có gì xảy ra. Bạn tắt hẳn Snapit rồi mở lại. Mở terminal và chạy:

```sh
pkill -9 snapit
snapit &
```

Trên Mac thì mở **Activity Monitor**, tìm **Snapit**, bấm nút **✕** rồi chọn **Force Quit**, sau đó mở lại Snapit.

Mẹo cho ai đang chạy bản dev: muốn dừng `npm run tauri dev` thì bấm <kbd>Ctrl</kbd> <kbd>C</kbd>, đừng bấm <kbd>Ctrl</kbd> <kbd>Z</kbd>. <kbd>Ctrl</kbd> <kbd>Z</kbd> chỉ tạm dừng chứ không tắt, mà một Snapit đang bị tạm dừng sẽ làm mọi Snapit khác phải đứng chờ theo.

## Dùng Wayland, lần chụp đầu tiên không hiện gì {#on-wayland-the-first-capture-never-shows-up}

Lần đầu tiên, GNOME sẽ hỏi bạn có cho Snapit chụp màn hình không, và Snapit phải đợi bạn trả lời mới chụp được. Hộp thoại này hay bị khuất sau cửa sổ khác hoặc nằm ở màn hình làm việc khác, bạn tìm thử rồi bấm cho phép. Nếu 30 giây mà chưa ai trả lời thì Snapit sẽ thôi đợi và báo cho bạn biết, lúc đó bạn bấm phím chụp lại là được. Vẫn không ăn thua thì tắt Snapit (từ biểu tượng trên cùng) rồi mở lại.

## Dùng Wayland, màn hình chớp một cái rồi Snapit mới hiện {#on-wayland-the-screen-flashes-before-snapit-opens}

Cái này bình thường, không phải lỗi đâu. Trên Wayland, app không được tự chụp màn hình, nên Snapit phải nhờ hệ thống chụp giùm, và mỗi lần chụp như vậy GNOME lại chớp màn hình một cái. Snapit không tắt cái chớp này được. Nếu bạn dùng nhiều màn hình thì có khi mỗi màn hình chớp một lần. Còn trên X11 và Mac thì không bị chớp.

## Copy xong mà không thấy thông báo {#no-notification-after-copying}

Bình thường mỗi lần copy, Snapit sẽ hiện một thông báo nhỏ. Không thấy thì nhiều khả năng máy bạn đang bật chế độ **Do Not Disturb** (không làm phiền). Thông báo vẫn có, chỉ là không bật lên thôi:

- **GNOME:** bấm vào đồng hồ ở giữa thanh trên cùng, thông báo nằm hết ở đó. Tắt **Do Not Disturb** ở phía dưới là lần sau sẽ thấy.
- **KDE Plasma:** bấm vào hình cái chuông ở góc màn hình, tắt **Do not disturb**.
- **Mac:** tắt **Focus** trong Control Center. Tiện thể kiểm tra trong **System Settings → Notifications** xem Snapit đã được phép gửi thông báo chưa.

Dù không thấy thông báo thì ảnh vẫn được copy và lưu bình thường. Bạn thử dán ra đâu đó, hoặc mở thư mục Pictures ra xem.

## Mac báo thiếu quyền Screen Recording {#it-says-screen-recording-permission-is-missing}

Vào **System Settings → Privacy & Security → Screen Recording**, gạt bật Snapit lên. Sau đó tắt Snapit (thanh menu → **Quit**) rồi mở lại.

## Cập nhật xong thì không chụp được nữa {#captures-stopped-working-after-an-update}

Mac hay quên quyền đã cấp mỗi lần app được cập nhật. Bạn vào **Screen Recording**, bấm nút **−** để xoá Snapit khỏi danh sách, thêm lại rồi mở lại Snapit.

## Mac báo "Snapit is damaged" {#macos-says-snapit-is-damaged}

Nếu tải từ trang Releases thì lẽ ra không bị chuyện này. Lỡ bị thì bạn mở Terminal, dán lệnh dưới đây vào rồi mở lại Snapit:

```sh
xattr -cr /Applications/Snapit.app
```

## Lưu ảnh thì báo file "already exists" {#saving-says-the-file-already-exists}

Tức là bạn gõ tên, ví dụ `abc`, mà trong thư mục đã có sẵn `abc.png` rồi. Snapit không bao giờ tự lưu đè lên file cũ. Bạn đặt tên khác, hoặc nếu muốn thay thật thì bấm chọn đúng file `abc.png` trong cửa sổ rồi xác nhận.

## Dùng Wayland, sau khi lưu hoặc chụp lại thì bấm phím không ăn {#on-wayland-keys-do-nothing-after-saving-or-capturing-again}

Trên vài máy dùng Wayland, cửa sổ lưu hoặc lần chụp kế tiếp không tự nhận bàn phím. Bạn chỉ cần bấm chuột vào nó một cái rồi gõ tiếp.

## Mở app lên thì báo phím chụp đã có app khác dùng {#it-says-the-capture-key-is-taken-when-the-app-starts}

Phím đó đang bị app khác giữ rồi. Bạn đổi sang phím khác: bấm biểu tượng Snapit → **Change hotkey…**

## Báo "Ignoring broken settings" {#it-says-ignoring-broken-settings}

File cài đặt của Snapit đang bị sai ở đâu đó. Snapit vẫn chạy bình thường bằng cài đặt mặc định và không đụng tới file của bạn. Bạn sửa lại file cho đúng, hoặc xoá luôn file đó đi, Snapit sẽ tự tạo file mới:

- Mac: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`
- Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json`

## Có bản cho Windows không? Có tải ảnh lên mạng để lấy link không? {#is-there-a-windows-version-or-upload-and-share-links}

Hiện tại thì chưa. Snapit muốn giữ cho thật gọn: chụp, vẽ, copy, lưu. Nếu bạn cần thêm tính năng gì thì cứ mở issue trên GitHub góp ý nhé.

## Làm hết rồi vẫn không được? {#still-stuck}

Bạn cứ [mở một issue trên GitHub](https://github.com/ngtrthvu3007/snapit/issues/new/choose), kể cả khi không chắc đó có phải lỗi hay không. Form sẽ hỏi bạn dùng phiên bản Snapit nào, máy gì. Phần còn lại chỉ cần kể bạn đã làm gì và chuyện gì xảy ra, viết tiếng Việt thoải mái. Riêng lỗi liên quan tới bảo mật thì xem phần [Bảo mật](./security.md#reporting-a-problem) để báo riêng.
