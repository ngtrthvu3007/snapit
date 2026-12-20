---
description: "Snapit giữ an toàn cho máy bạn thế nào, đợt rà soát bảo mật tháng 12/2026 đã sửa những gì, còn gì cần lưu ý và báo lỗi bảo mật ở đâu."
---

# Bảo mật

Trang này kể lại Snapit giữ an toàn cho màn hình và máy của bạn ra sao, đợt rà soát hồi tháng 12/2026 đã phát hiện và sửa những gì, còn gì chưa xử lý được. Bạn muốn tự kiểm chứng thì mọi thứ đều có trong [mã nguồn](https://github.com/ngtrthvu3007/snapit).

## Snapit được làm để an toàn ra sao {#how-snapit-is-built-to-be-safe}

- **Không lên mạng.** Snapit không có chút khả năng kết nối internet nào. Không tài khoản, không kiểm tra cập nhật, không theo dõi. Các cửa sổ của Snapit cũng chỉ mở được file của chính nó.
- **Ảnh chụp chỉ nằm tạm trong bộ nhớ.** Tới lúc bạn copy, lưu hoặc huỷ là hết. Snapit không tự lưu gì xuống máy, trừ khi bạn bấm lưu hoặc dùng **Copy screen**.
- **Chỉ xin đúng quyền cần dùng.** Mỗi cửa sổ của Snapit chỉ làm được đúng việc của nó, và Snapit không bao giờ chạy chương trình nào khác.
- **Không lưu đè file của bạn.** Trùng tên thì Snapit luôn hỏi trước.
- **File tải về kiểm chứng được.** Mỗi bản phát hành đều do GitHub tự build từ mã nguồn công khai, kèm file `SHA256SUMS` để bạn kiểm tra.

## Đợt rà soát tháng 12/2026 {#review-december-2026}

| Phát hiện gì                                                                                                         | Mức độ          | Đã xử lý thế nào                                                                                                   |
| -------------------------------------------------------------------------------------------------------------------- | --------------- | ------------------------------------------------------------------------------------------------------------------ |
| Lúc GitHub build bản phát hành, một "chìa khoá" có quyền sửa dự án bị để lại ở chỗ mà đoạn code khác có thể đọc được. | Trung bình      | Đã sửa, chìa khoá không còn bị để lại nữa.                                                                         |
| Trên Mac, một chương trình khác có thể nhờ Snapit chụp cả màn hình của bạn, mà macOS không hề hỏi bạn.                | Trung bình–thấp | Đã sửa. Trên Mac, Snapit bỏ qua mọi yêu cầu kiểu đó. Muốn chụp nguyên màn hình thì dùng **Copy screen** trên thanh menu. |
| File tải về không có cách nào để kiểm tra, nên bạn không biết file có bị lỗi hay bị tráo không.                       | Thấp            | Đã sửa. Bản nào cũng có `SHA256SUMS`, xem cách dùng ở [Kiểm tra file](./install.md#check-the-download-optional).    |
| Địa chỉ nội bộ Snapit dùng để hiện ảnh chụp trả lời cho mọi trang, chứ không riêng trang của Snapit.                  | Thấp            | Đã sửa, giờ chỉ trang của Snapit đọc được. Mà kể cả trước đây cũng không có trang bên ngoài nào với tới được.     |
| Trên máy Mac nhiều người dùng chung, một tài khoản khác có thể làm Snapit của bạn không mở lên được. Họ không xem được gì cả. | Thấp     | Chưa sửa được vì lỗi nằm trong một thư viện Snapit dùng. Gặp chuyện này thì bạn khởi động lại máy là được.          |
| Có cảnh báo về `glib`, một thư viện Linux nằm bên dưới bộ công cụ Snapit dùng. Snapit không dùng tới phần bị lỗi.     | Rất thấp        | Chưa sửa, đợi bộ công cụ cập nhật lên bản mới.                                                                     |

Công cụ quét thư viện hiện không báo lỗi bảo mật nào, và mỗi tuần Dependabot đều tự đề xuất cập nhật.

## Mấy điều bạn nên biết {#things-to-know}

- **Bản cho Mac chưa được Apple duyệt.** Vì vậy lần đầu mở, macOS mới bắt bạn bấm Open Anyway. Bạn chỉ nên tải Snapit từ [trang Releases](https://github.com/ngtrthvu3007/snapit/releases) và kiểm tra lại bằng `SHA256SUMS`.
- **Bộ nhớ tạm là dùng chung.** Ảnh bạn copy sẽ nằm trong đó tới khi bạn copy thứ khác. Nếu máy có app lưu lịch sử copy thì ảnh cũng nằm trong lịch sử đó.
- **Copy screen có lưu file.** Ảnh chụp bằng Copy screen nằm trong thư mục Pictures, không dùng nữa thì bạn xoá đi.
- **Trên Linux ([Wayland](./install.md#setting-the-capture-key-on-wayland)), chương trình nào cũng gọi được `snapit --capture-screen`.** Nhưng Linux vốn đã cho các app bình thường chụp màn hình rồi, nên việc này không cho chúng thêm quyền gì mới.

Muốn biết Snapit tạo những file nào và xin quyền gì, xem trang [Snapit làm gì trên máy bạn](./your-computer.md).

## Báo lỗi {#reporting-a-problem}

- **Lỗi bảo mật:** bạn báo riêng giúp qua [GitHub security advisories](https://github.com/ngtrthvu3007/snapit/security/advisories/new), đừng đăng công khai thành issue nhé. Trong vòng một tuần sẽ có phản hồi.
- **Lỗi thường:** cứ [mở một issue](https://github.com/ngtrthvu3007/snapit/issues/new/choose), lỗi nhỏ cỡ nào cũng đáng báo. Viết tiếng Việt thoải mái.
