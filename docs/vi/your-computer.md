---
description: "Mọi file, cài đặt và quyền Snapit dùng trên Mac và Linux, cách đổi từng thứ, và cách gỡ Snapit sạch hoàn toàn."
---

# Snapit làm gì trên máy bạn

Trang này liệt kê hết những gì Snapit tạo ra, thay đổi hay xin quyền trên máy bạn: nằm ở đâu, và muốn đổi hay bỏ thì làm thế nào. Máy là của bạn, muốn giữ hay tắt cái gì là quyền của bạn.

## Nhìn qua một lượt {#at-a-glance}

| Cái gì               | Nằm ở đâu                                                                                                                                         | Cách đổi                                                                      |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| File cài đặt         | macOS: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`<br>Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json` | Biểu tượng Snapit, hoặc sửa file ([xem bên dưới](#the-settings-file))         |
| Tự bật khi mở máy    | macOS: `~/Library/LaunchAgents/Snapit.plist`<br>Linux: `~/.config/autostart/Snapit.desktop`                                                     | Biểu tượng Snapit → **Start at login**                                        |
| Phím chụp            | Trong file cài đặt. Trên [Wayland](./install.md#setting-the-capture-key-on-wayland) thì nằm trong cài đặt bàn phím của máy                                                                           | Biểu tượng Snapit → **Change hotkey…**, hoặc cài đặt bàn phím trên Wayland    |
| Ảnh đã copy          | Clipboard của bạn, tới khi bạn copy thứ khác                                                                                                      | Không cần dọn                                                                 |
| Ảnh đã lưu           | Nơi bạn chọn khi lưu. **Copy screen** lưu vào thư mục lưu ảnh (mặc định là **Pictures**) với tên `Snapit_<ngày>_<giờ>.png`| Di chuyển hoặc xoá như file bình thường                                       |
| Thông báo            | Danh sách thông báo của máy, sau mỗi lần copy                                                                                                     | Cài đặt thông báo, hoặc Do Not Disturb                                        |
| Quyền chụp màn hình  | macOS: **Privacy & Security → Screen Recording**. GNOME trên Wayland: hỏi một lần rồi nhớ                                                         | Tắt ở đó. Snapit sẽ không chụp được tới khi bạn cho phép lại                  |

Chỉ có nhiêu đó thôi. Ngoài cái biểu tượng trên thanh menu, Snapit không chạy ngầm gì khác, không lên mạng, và ảnh chụp chỉ nằm tạm trong bộ nhớ tới lúc bạn copy, lưu hoặc huỷ. Xem thêm ở trang [Quyền riêng tư](./privacy.md).

## File cài đặt {#the-settings-file}

Lần đầu chạy, Snapit tự tạo file này. Bên trong trông như vầy:

```json
{
  "hotkey": "PrintScreen",
  "autostart_initialized": true,
  "save_folder": null
}
```

- `hotkey`: phím chụp đang dùng. Ví dụ `"PrintScreen"`, `"F9"`, `"Control+Shift+KeyS"`, hay `"CommandOrControl+Shift+2"` (mặc định trên Mac). Muốn đổi thì dùng **Change hotkey…** là dễ nhất, nó còn kiểm tra giúp xem phím đó có app nào khác dùng chưa.
- `autostart_initialized`: lần chạy đầu tiên, Snapit tự bật chế độ "tự bật khi mở máy" đúng một lần. Dòng này để nó nhớ là đã làm rồi, nên sau này bạn tắt đi thì nó không tự bật lại nữa. Bạn cứ để nguyên dòng này.
- `save_folder`: thư mục lưu ảnh khi bấm Save hay Copy screen, ví dụ `"/home/ban/Screenshots"`. Để `null` nghĩa là lưu vào Pictures. Muốn đổi thì dùng **Save folder…** cho tiện.

Nếu muốn tự sửa file bằng tay, bạn tắt Snapit trước (biểu tượng → **Quit**), sửa và lưu file, rồi mới mở lại Snapit. Lỡ sửa sai thì Snapit sẽ báo, tạm dùng cài đặt mặc định và để nguyên file cho bạn sửa lại. Muốn làm lại từ đầu thì xoá file đi là xong.

## Muốn tắt bớt thì làm sao {#turning-things-off}

- **Tự bật khi mở máy:** bấm biểu tượng Snapit → **Start at login**. Snapit sẽ nhớ lựa chọn của bạn.
- **Thông báo:** tắt thông báo của Snapit trong phần cài đặt thông báo của máy, hoặc bật Do Not Disturb. Tắt rồi thì copy và lưu vẫn chạy như thường.
- **Quyền chụp màn hình:** trên Mac thì gỡ trong mục Screen Recording. Trên GNOME thì chính máy bạn ghi nhớ câu trả lời, không nằm trong Snapit.
- **Không muốn Copy screen tự lưu ảnh:** thì dùng phím chụp rồi bấm <kbd>Ctrl</kbd> <kbd>A</kbd>, <kbd>Ctrl</kbd> <kbd>C</kbd>. Chỉ riêng **Copy screen** là tự lưu file.

## Gỡ Snapit cho sạch {#removing-snapit-completely}

1. Tắt Snapit: bấm biểu tượng → **Quit**.
2. Gỡ app:
   - macOS: kéo **Snapit** từ Applications vào Thùng rác.
   - Ubuntu, Debian: `sudo apt remove snapit`
   - AppImage: xoá file đi.
3. Xoá nốt mấy file Snapit để lại:

   ::: code-group

   ```sh [macOS]
   rm -rf ~/Library/Application\ Support/io.github.ngtrthvu3007.Snapit
   rm -f ~/Library/LaunchAgents/Snapit.plist
   ```

   ```sh [Linux]
   rm -rf ~/.config/io.github.ngtrthvu3007.Snapit
   rm -f ~/.config/autostart/Snapit.desktop
   ```

   :::

4. Nếu dùng Wayland thì vào cài đặt bàn phím xoá mấy phím tắt đã tạo. Trên Mac thì gỡ Snapit khỏi mục **Screen Recording**.

Ảnh bạn đã lưu thì vẫn nằm nguyên đó, không mất.
