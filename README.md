# FrameX

**Chụp màn hình, ghi chú, cắt nhỏ, chia sẻ nhanh.** Ứng dụng Windows 10/11 viết bằng Rust, không cần cài đặt, chạy nền ở khay hệ thống. Giao diện vẽ bằng GDI+ nên chữ, nét vẽ, icon và bo góc đều mịn (không răng cưa).

## Tải về

Vào [Releases](../../releases), tải `FrameX-win64.zip`, giải nén và mở `FrameX.exe`.

## Phím tắt chụp

| Phím | Chức năng |
|---|---|
| `Ctrl+Shift+Z` hoặc `Ctrl+PrtSc` | Chụp vùng chữ nhật |
| `PrtSc` | Toàn màn hình |
| `Alt+PrtSc` | Cửa sổ hiện hành |
| `Shift+PrtSc` | Chọn cửa sổ |
| `Ctrl+Alt+Shift+PrtSc` | Vùng kích thước cố định |
| `Ctrl+Alt+R` | Bắt đầu / dừng quay vùng chọn (cần `ffmpeg.exe`) |

Nếu `PrtSc` không ăn: Windows Settings > Accessibility > Keyboard > tắt "Use the Print screen button to open screen capture".

## Khi đang chụp

- Kéo 8 chấm tròn quanh vùng chọn để cắt nhỏ hoặc mở rộng.
- Thanh công cụ chia nhóm: công cụ vẽ | hoàn tác | copy, lưu, chia sẻ | đóng. Dòng trạng thái bên dưới tự hiện tên + phím tắt khi rê chuột.
- Phím số: `1` Chọn/dời, `2` Bút, `3` Đường, `4` Mũi tên, `5` Khung, `6` Elip, `7` Dạ quang, `8` Chữ, `9` Số tự động, `0` Làm mờ.
- Giữ `Shift` khi vẽ: đường 45°, hình vuông, hình tròn. Lăn chuột: đổi độ dày nét.
- `Enter` / `Ctrl+C` chép ảnh và đóng. `Ctrl+S` lưu PNG. `Ctrl+Z` / `Ctrl+Y` hoàn tác / làm lại. `Ctrl+A` chọn cả màn hình. `Esc` thoát.

## Chia sẻ vào app nhắn tin

Bấm nút Chia sẻ (icon 3 chấm nối) rồi chọn Zalo, Telegram, Messenger hoặc Facebook. FrameX chép ảnh vào clipboard, đưa cửa sổ app đó lên trên cùng rồi tự dán (Ctrl+V) vào khung chat đang mở. Người dùng tự bấm Enter để gửi, FrameX không tự gửi tin.

- Nếu app chưa mở, FrameX mở app (hoặc bản web) và để ảnh trong clipboard để bạn dán.
- Messenger đã ngừng bản desktop từ 15/12/2025, nên mục Messenger mở facebook.com/messages trên trình duyệt.

## Cấu hình

Lần chạy đầu tạo `framex.ini` cạnh exe: thư mục lưu, độ trễ, chụp kèm con trỏ, vùng cố định, ffmpeg, fps, audio.

## Build

```
cargo build --release
```

File ra ở `target/release/framex.exe`, icon ứng dụng được `build.rs` tự vẽ và nhúng vào exe.
