# FrameX

**Chụp màn hình, ghi chú, cắt nhỏ.** Ứng dụng Windows 10/11 viết bằng Rust, chạy nền ở khay hệ thống, không cần cài đặt. Tải `FrameX-win64.zip` ở trang [Releases](../../releases).

## Phím tắt chụp

| Phím | Chức năng |
|---|---|
| `Ctrl+Shift+Z` / `Ctrl+PrtSc` | Chụp vùng chữ nhật |
| `PrtSc` | Toàn màn hình |
| `Alt+PrtSc` | Cửa sổ hiện hành |
| `Shift+PrtSc` | Chọn cửa sổ |
| `Ctrl+Alt+Shift+PrtSc` | Vùng kích thước cố định |
| `Ctrl+Alt+S` | Chụp cuộn xuống (web, tài liệu) |
| `Ctrl+Alt+Shift+S` | Chụp cuộn lên (chat Zalo, Messenger, Telegram, WhatsApp) |
| `Ctrl+Alt+C` | Hút màu (kính lúp, #HEX / RGB) |
| `Ctrl+Alt+M` | Thước đo pixel |
| `Ctrl+Alt+R` | Quay / dừng quay (cần ffmpeg.exe) |

Chuột phải vào icon khay: chụp hẹn giờ 3s/5s, ảnh gần đây, mở cấu hình, khởi động cùng Windows.

## Trình chỉnh sửa

- Công cụ (phím số): `1` Chọn/dời, `2` Bút, `3` Đường, `4` Mũi tên, `5` Khung, `6` Elip, `7` Dạ quang, `8` Chữ, `9` Số tự động, `0` Làm mờ, `C` Cắt (Crop).
- Cắt: kéo chọn vùng nhỏ bên trong ảnh, thả chuột để cắt; nét ghi chú được giữ. Kéo 8 chấm viền để tinh chỉnh hoặc mở rộng lại.
- Chữ: hàng dưới thành thanh định dạng (màu, cỡ - / px / +, in đậm B, kiểu Chữ / Hộp / Note). Shift+Enter xuống dòng, bấm lại vào chữ để sửa.
- Cỡ ▾: giữ nguyên hoặc thu ngang 1920 / 1280 / 800 px, tuỳ chọn lưu JPG nén nhẹ.
- Ghim: ghim ảnh nổi trên cùng. Lăn chuột để phóng to/thu nhỏ, Ctrl+lăn chỉnh độ mờ, kéo để di chuyển, chuột phải mở menu, Esc đóng.
- OCR: trích chữ bằng Windows.Media.Ocr (offline). Cần cài gói ngôn ngữ Tiếng Việt của Windows (Settings > Time & language > Language).
- Lưu ▾: Lưu nhanh (Ctrl+S), Lưu vào nơi khác... (Ctrl+Shift+S, chọn .png hoặc .jpg), Mở thư mục lưu.
- `Enter` / `Ctrl+C` chép ảnh, `Ctrl+Z` / `Ctrl+Y`, `Delete`, `Ctrl+A`, `Esc`.

## Chụp cuộn

Kéo chọn đúng khung tin nhắn hoặc nội dung trang (tránh thanh tiêu đề cố định). FrameX tự cuộn chuột và ghép ảnh theo phần trùng lặp; nhấn `Esc` để dừng sớm. Xong hiện menu: lưu nhanh, lưu nơi khác, sao chép, OCR, hoặc sao chép rồi mở Zalo / Messenger / Telegram để bạn dán (Ctrl+V). Tinh chỉnh tốc độ trong `framex.ini` (`scroll_wait_ms`, `scroll_notches`).

## Build

```
cargo build --release
```
