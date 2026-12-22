---
description: "Cách dùng Snapit: khoanh vùng, vẽ mũi tên, khung, chữ, tô sáng, copy hoặc lưu ảnh, chụp nguyên màn hình và đổi phím chụp."
---

<script setup>
import { withBase } from "vitepress";
</script>

# Cách dùng

<video :poster="withBase('/images/demo-poster.webp')" autoplay muted loop playsinline style="width:100%;border-radius:8px">
  <source :src="withBase('/images/demo.mp4')" type="video/mp4" />
  <source :src="withBase('/images/demo.webm')" type="video/webm" />
</video>

## Chụp màn hình {#capture}

1. Bấm phím chụp: trên Mac là <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd>, trên Linux là <kbd>PrintScreen</kbd>, hoặc phím bạn đã tự đặt. Không nhớ phím thì bấm biểu tượng Snapit → **Capture** cũng được.
2. Màn hình sẽ đứng lại và tối đi một chút. Bạn kéo chuột khoanh chỗ cần chụp. Muốn chỉnh to nhỏ thì kéo cạnh hoặc góc, muốn dời chỗ thì kéo ở giữa. Con số nhỏ phía trên cho biết ảnh chụp ra sẽ to cỡ nào.

   ![Vùng vừa khoanh: phần còn lại tối đi, viền nét đứt, con số kích thước ở trên và thanh công cụ ở dưới](/images/select.png)

3. Chọn công cụ trên thanh nằm ngay dưới vùng khoanh rồi vẽ lên ảnh.

   ![Khung đỏ quanh ngọn hải đăng, một mũi tên, một dòng ghi chú và giờ 06:30 được tô vàng](/images/draw.png)

4. Xong thì bấm <kbd>⌘</kbd> <kbd>C</kbd> để copy, qua chỗ khác dán vào là được. Sẽ có thông báo nhỏ hiện lên cho bạn biết ảnh đã copy. Còn muốn lưu thành file ảnh thì bấm <kbd>⌘</kbd> <kbd>S</kbd>.

Máy cắm nhiều màn hình thì màn hình nào cũng đứng lại, bạn khoanh ở màn hình nào cũng được. Có điều mỗi lần chỉ khoanh được trong một màn hình thôi, kéo tới mép màn hình là vùng khoanh dừng lại.

## Vài ví dụ {#examples}

**Chụp lỗi gửi cho đồng nghiệp**

1. Bấm phím chụp.
2. Khoanh chỗ đang bị lỗi.
3. Vẽ một cái khung quanh nó, thêm mũi tên chỉ vào, rồi chọn **T** để gõ vài chữ giải thích.
4. Bấm <kbd>Ctrl</kbd> <kbd>C</kbd> (trên Mac là <kbd>⌘</kbd> <kbd>C</kbd>), qua khung chat bấm <kbd>Ctrl</kbd> <kbd>V</kbd> để dán.

**Gửi nguyên màn hình**

Bấm phím chụp, rồi <kbd>Ctrl</kbd> <kbd>A</kbd> để chọn hết, rồi <kbd>Ctrl</kbd> <kbd>C</kbd>. Nếu không cần vẽ gì thì còn nhanh hơn: bấm biểu tượng Snapit → **Copy screen**.

**Lưu ảnh lại để dùng sau**

Bấm phím chụp, khoanh vùng, rồi bấm <kbd>Ctrl</kbd> <kbd>S</kbd>. Cửa sổ lưu sẽ mở sẵn thư mục lưu ảnh (mặc định là Pictures), tên file đặt sẵn kiểu `Snapit_2026-12-20_09-05-07.png`. Bạn gõ tên mình thích, ví dụ `hoa-don`, là có file `hoa-don.png`.

## Chụp nguyên màn hình chỉ với một cú bấm {#copy-the-whole-screen-in-one-go}

Bấm biểu tượng Snapit → **Copy screen**. Snapit chụp luôn cả màn hình chính và copy sẵn cho bạn, không cần khoanh vùng. Ảnh cũng được lưu vào thư mục lưu ảnh với tên `Snapit_<ngày>_<giờ>.png`, và thông báo hiện lên sẽ cho bạn biết file nằm ở đâu. Nếu cắm nhiều màn hình thì nó chụp màn hình chính.

Trên Linux, bạn có thể gán việc này vào một phím cho tiện: tạo phím tắt chạy lệnh `snapit --capture-screen` (nếu dùng Wayland thì làm giống hệt phần [đặt phím chụp](./install.md#setting-the-capture-key-on-wayland)).

## Thanh công cụ {#toolbar}

![Thanh công cụ của Snapit](/images/toolbar.png)

Đi từ trái qua phải: bút vẽ tự do, đường thẳng, mũi tên, khung chữ nhật, bút tô sáng và chữ. Kế đó là 8 màu có sẵn và một nút để chọn màu khác. Cuối cùng là các nút hoàn tác, copy, lưu và đóng.

Đang chọn công cụ nào mà muốn bỏ thì bấm lại vào nó. Lúc đó kéo chuột trong vùng khoanh sẽ là dời vùng khoanh đi chỗ khác.

**Gõ chữ:** chọn **T**, bấm vào chỗ muốn viết rồi gõ. Bấm <kbd>Enter</kbd> là xong, <kbd>Shift</kbd> <kbd>Enter</kbd> để xuống dòng, <kbd>Esc</kbd> nếu muốn bỏ. Đang gõ dở mà bấm **Copy** luôn cũng không sao, chữ vẫn được giữ lại trong ảnh.

## Phím tắt {#shortcuts}

| Muốn làm gì                | Trên Mac                  | Trên Linux                   |
| -------------------------- | ------------------------- | ---------------------------- |
| Chọn cả màn hình           | <kbd>⌘</kbd> <kbd>A</kbd> | <kbd>Ctrl</kbd> <kbd>A</kbd> |
| Copy rồi đóng luôn         | <kbd>⌘</kbd> <kbd>C</kbd> | <kbd>Ctrl</kbd> <kbd>C</kbd> |
| Lưu thành file ảnh (PNG)   | <kbd>⌘</kbd> <kbd>S</kbd> | <kbd>Ctrl</kbd> <kbd>S</kbd> |
| Xoá nét vừa vẽ             | <kbd>⌘</kbd> <kbd>Z</kbd> | <kbd>Ctrl</kbd> <kbd>Z</kbd> |
| Thôi, không chụp nữa       | <kbd>Esc</kbd>            | <kbd>Esc</kbd>               |

Đang bật bộ gõ tiếng Việt (Unikey, ibus…) thì các phím này vẫn chạy bình thường.

## Lưu ảnh {#saving}

- Cửa sổ lưu mở sẵn thư mục **Pictures**, tên file đặt theo giờ chụp, ví dụ `Snapit_2026-11-18_09-05-07.png`.
- Muốn lưu chỗ khác thì bấm biểu tượng Snapit → **Save folder…** rồi chọn thư mục. Từ đó về sau cửa sổ lưu và **Copy screen** đều dùng thư mục này.
- Bấm <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd> thì chỉ copy thôi, không lưu file nào cả. Muốn giữ lại file thì bấm <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, hoặc dùng **Copy screen**, vừa copy vừa lưu luôn.
- Bạn chỉ cần gõ tên, ví dụ `abc`, Snapit tự thêm đuôi thành `abc.png`. Nếu trong thư mục đã có `abc.png` thì Snapit sẽ không lưu đè lên. Muốn thay file cũ thật thì bấm chọn đúng file `abc.png` trong cửa sổ rồi xác nhận.
- Lỡ bấm lưu mà đổi ý thì bấm **Cancel**, bạn sẽ quay về ảnh đang chụp, những gì đã vẽ vẫn còn nguyên.

## Mấy điều nên biết {#good-to-know}

- Khi đã vẽ lên ảnh rồi, bấm ra ngoài vùng khoanh sẽ không làm mất nét vẽ. Muốn làm lại từ đầu thì bấm <kbd>Esc</kbd> rồi chụp lại.
- Ảnh chụp ra nét y như màn hình. Ví dụ trên Mac màn hình Retina, khoanh vùng 460 × 350 sẽ ra ảnh 920 × 700.
- Đang chụp dở mà bấm phím chụp lần nữa thì sẽ không có gì xảy ra.

## Đổi phím chụp {#changing-the-capture-key}

Bấm biểu tượng Snapit → **Change hotkey…**, bấm tổ hợp phím bạn muốn rồi bấm **Save**. Dùng được ngay, không cần mở lại app.

Ví dụ muốn chụp bằng <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd>: mở **Change hotkey…**, bấm vào ô trống, giữ <kbd>Ctrl</kbd> và <kbd>Shift</kbd> rồi bấm <kbd>S</kbd>, xong bấm **Save**.

![Cửa sổ Change hotkey đang hiện tổ hợp phím vừa bấm](/images/hotkey.png)

- Nếu dùng chữ cái, số hoặc phím cách thì phải bấm kèm <kbd>⌘</kbd>, <kbd>Ctrl</kbd>, <kbd>Alt</kbd> hoặc <kbd>Shift</kbd>. Còn F1–F24, PrintScreen, Pause, ScrollLock và Insert thì dùng một mình được.
- Nếu phím đó đã có app khác dùng rồi, Snapit sẽ báo cho bạn và giữ nguyên phím cũ.
- Trên Wayland, cửa sổ này chỉ hướng dẫn bạn đặt phím trong cài đặt của máy thôi. Xem phần [Cài đặt](./install.md#setting-the-capture-key-on-wayland).

## Cài đặt {#settings}

Snapit đang chạy mà bạn mở nó thêm lần nữa (từ danh sách app hay Dock) thì sẽ hiện cửa sổ cài đặt: thư mục lưu ảnh, phím chụp và chế độ tự bật khi mở máy, chỗ nào cũng có nút để đổi. Mấy mục này cũng có sẵn trong menu của biểu tượng Snapit.

## Tự bật khi mở máy {#start-at-login}

Mặc định Snapit tự bật mỗi khi bạn đăng nhập vào máy. Muốn tắt (hay bật lại) thì bấm biểu tượng Snapit → **Start at login**. Snapit sẽ nhớ lựa chọn của bạn.

<small>Ảnh ngọn hải đăng trong ví dụ: Nick Diamantidis, Unsplash.</small>
