---
description: "Cách tải và cài Snapit trên Mac, Ubuntu, Debian và các bản Linux khác, bật quyền chụp màn hình, đặt phím chụp trên Wayland."
---

# Cài đặt

## Tải file nào? {#download}

Bạn vào trang **Releases** (bấm nút **Download** ở trên cùng), kéo xuống phần **Assets** và tải đúng một file theo máy mình:

| Máy bạn đang dùng                    | Tải file                  |
| ------------------------------------ | ------------------------- |
| Mac (chip Apple hay Intel đều được), macOS 13 trở lên | `Snapit_…_universal.dmg`  |
| Ubuntu hoặc Debian                   | `Snapit_…_amd64.deb`      |
| Các bản Linux khác                   | `Snapit_…_amd64.AppImage` |

Không cần cài thêm gì khác.

### Kiểm tra file có chuẩn không (không bắt buộc) {#check-the-download-optional}

Nếu muốn chắc file bạn tải về đúng là bản gốc, không bị lỗi hay bị ai tráo, thì tải thêm file `SHA256SUMS` ở cùng trang, để chung thư mục với file kia. Mở terminal ngay trong thư mục đó rồi chạy:

::: code-group

```bash [macOS]
shasum -a 256 -c SHA256SUMS --ignore-missing
```

```bash [Linux]
sha256sum -c SHA256SUMS --ignore-missing
```

:::

Thấy chữ `OK` hiện sau tên file là yên tâm dùng. Còn nếu báo lỗi thì xoá file đó đi và tải lại.

Nếu máy bạn có sẵn [GitHub CLI](https://cli.github.com/) (lệnh `gh`) thì còn một cách nữa: hỏi thẳng GitHub xem file này có đúng là file đã phát hành cho phiên bản đó không:

```sh
gh release verify-asset v1.0.1-beta.4 ./Snapit_1.0.1-beta.4_amd64.deb -R ngtrthvu3007/snapit
```

Nhớ đổi số phiên bản và tên file cho đúng với file bạn tải.

## Trên Mac {#macos}

1. Mở file `.dmg`, kéo biểu tượng Snapit thả vào thư mục **Applications**.
2. Mở Snapit lên. Lần đầu macOS sẽ chặn lại vì Apple chưa duyệt app này. Bạn vào **System Settings → Privacy & Security**, kéo xuống dưới rồi bấm **Open Anyway** (vẫn mở).
3. Bấm thử <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd>. macOS sẽ hỏi có cho Snapit chụp màn hình không. Bạn vào **Privacy & Security → Screen Recording** và gạt bật Snapit lên. Sau đó tắt Snapit đi (bấm biểu tượng trên thanh menu → **Quit**) rồi mở lại là dùng được.

Từ giờ Snapit nằm sẵn trên thanh menu và tự bật mỗi lần bạn mở máy.

::: tip Vừa cập nhật Snapit xong thì không chụp được nữa?
Thỉnh thoảng macOS quên mất quyền đã cấp sau khi app được cập nhật. Bạn vào lại **Screen Recording**, bấm nút **−** để xoá Snapit khỏi danh sách, thêm lại rồi mở lại Snapit là được.
:::

## Trên Ubuntu / Debian {#ubuntu-debian}

Bấm đúp vào file `.deb` để cài như mọi app khác. Hoặc nếu quen dùng terminal thì chạy:

```sh
sudo apt install ./Snapit_*_amd64.deb
```

## Trên các bản Linux khác (AppImage) {#other-linux-appimage}

File AppImage không cần cài, chỉ cần cho phép nó chạy rồi mở lên:

```sh
chmod +x Snapit_*_amd64.AppImage
./Snapit_*_amd64.AppImage
```

## Đặt phím chụp trên Wayland {#setting-the-capture-key-on-wayland}

Ubuntu bây giờ mặc định dùng Wayland (xem giải thích ngay bên dưới), mà Wayland thì không cho app tự "giữ" một phím tắt riêng. Nên bạn phải tự tạo phím tắt trong phần cài đặt của máy, bảo nó mỗi lần bấm thì gọi Snapit. Làm một lần là xong.

::: info Wayland là gì?
Trên Linux, phần lo việc vẽ cửa sổ lên màn hình có hai loại: loại cũ là **X11**, loại mới là **Wayland**. Ubuntu, Fedora hay Debian bây giờ đều dùng Wayland làm mặc định. Để an toàn, Wayland không cho app nào được "nghe lén" bàn phím của bạn suốt ngày, nên Snapit không tự đặt phím chụp được. Bạn không cần đổi gì cả, chỉ cần làm theo mấy bước bên dưới.

Muốn tìm hiểu thêm thì đọc [Wayland trên Wikipedia tiếng Việt](https://vi.wikipedia.org/wiki/Wayland) hoặc [trang chính thức của Wayland](https://wayland.freedesktop.org/) (tiếng Anh).
:::

Không biết máy mình đang dùng loại nào? Gõ `echo $XDG_SESSION_TYPE` vào terminal. Ra `wayland` thì làm theo phần này. Ra `x11` thì bỏ qua luôn, phím <kbd>PrintScreen</kbd> đã chạy sẵn rồi.

### GNOME (Ubuntu, Fedora, Debian) {#gnome-ubuntu-fedora-debian}

1. Mở **Settings → Keyboard → View and Customize Shortcuts**.
2. Nếu muốn dùng phím <kbd>Print</kbd>, bạn vào mục **Screenshots** trước và xoá phím tắt chụp màn hình có sẵn của GNOME đi, không thì hai bên sẽ giành nhau.
3. Vào **Custom Shortcuts**, bấm dấu **+** rồi điền:

   | Ô        | Điền vào                                                              |
   | -------- | --------------------------------------------------------------------- |
   | Name     | `Snapit`                                                              |
   | Command  | `snapit --capture`                                                    |
   | Shortcut | <kbd>Print</kbd>, hoặc <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd> |

4. Bấm thử phím vừa đặt. Lần đầu GNOME sẽ hỏi có cho Snapit chụp màn hình không, bạn bấm cho phép là xong.

### KDE Plasma {#kde-plasma}

Vào **System Settings → Keyboard → Shortcuts → Add New → Command or Script…**, gõ `snapit --capture`, bấm vào nút phím tắt rồi bấm phím bạn muốn dùng.

### Nếu bạn dùng bản AppImage {#using-the-appimage}

Lúc này ô lệnh phải là đường dẫn đầy đủ tới file AppImage. Ví dụ file của bạn nằm trong thư mục `~/Applications` thì điền:

```sh
/home/you/Applications/Snapit_1.0.1_amd64.AppImage --capture
```

Nhớ đổi `you` thành tên người dùng của bạn và sửa tên file cho đúng. Mẹo nhỏ: kéo thả file vào terminal là nó tự hiện đường dẫn đầy đủ.

### Thêm một phím để chụp nguyên màn hình {#a-second-key-for-the-whole-screen}

Bạn tạo thêm một phím tắt y như trên, nhưng lệnh là `snapit --capture-screen` và chọn phím khác, ví dụ <kbd>Shift</kbd> <kbd>Print</kbd>. Bấm phím này là Snapit chụp luôn cả màn hình chính, copy sẵn và lưu vào thư mục Pictures, không cần khoanh vùng gì cả.

### Thử xem chạy chưa {#check-it-works}

Mở Snapit lên, rồi gõ lệnh này vào terminal:

```sh
snapit --capture
```

Nếu màn hình đứng lại thì lệnh đúng rồi, chỉ cần xem lại phần phím tắt. Trong lúc chưa đặt được phím, bạn vẫn chụp được bằng cách bấm biểu tượng Snapit trên thanh trên cùng → **Capture**.
