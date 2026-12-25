# FrameX

**Chụp màn hình, ghi chú, cắt nhỏ.** Ứng dụng Windows 10/11 viết bằng Rust, chỉ dùng Win32/GDI nên rất nhẹ, không cần cài đặt, chạy nền ở khay hệ thống.

## Tải về

Vào trang [Releases](../../releases), tải `FrameX-win64.zip`, giải nén và mở `FrameX.exe`. File được GitHub Actions tự build mỗi lần push.

## Phím tắt chụp

| Phím | Chức năng |
|---|---|
| `Ctrl+Shift+Z` hoặc `Ctrl+PrtSc` | Chụp vùng chữ nhật |
| `PrtSc` | Toàn màn hình |
| `Alt+PrtSc` | Cửa sổ hiện hành |
| `Shift+PrtSc` | Chọn cửa sổ (rê chuột, bấm để chụp) |
| `Ctrl+Alt+Shift+PrtSc` | Vùng kích thước cố định |
| `Ctrl+Alt+R` | Bắt đầu / dừng quay vùng chọn (cần `ffmpeg.exe`) |

Nếu `PrtSc` không ăn: Windows Settings > Accessibility > Keyboard > tắt "Use the Print screen button to open screen capture".

## Khi đang chụp

- Kéo 8 điểm quanh vùng chọn để **cắt nhỏ / mở rộng** vùng chụp.
- Công cụ (phím số): `1` Chọn/dời, `2` Bút, `3` Đường, `4` Mũi tên, `5` Khung, `6` Elip, `7` Dạ quang, `8` Chữ, `9` Số tự động, `0` Làm mờ.
- Giữ `Shift` khi vẽ: đường 45°, hình vuông, hình tròn. Lăn chuột: đổi độ dày nét / cỡ chữ.
- Công cụ Chữ: bấm để gõ, `Enter` xong, bấm lại vào chữ để sửa. Công cụ Chọn: kéo để dời, `Delete` để xoá.
- `Enter` / `Ctrl+C` chép ảnh và đóng. `Ctrl+S` lưu PNG (và chép). `Ctrl+Z` / `Ctrl+Y` hoàn tác / làm lại. `Ctrl+A` chọn cả màn hình. `Esc` thoát. Chuột phải: chọn lại vùng.

## Cấu hình

Lần chạy đầu tạo `framex.ini` cạnh exe: thư mục lưu, độ trễ, chụp kèm con trỏ, kích thước vùng cố định, đường dẫn ffmpeg, fps, thiết bị audio. Sửa xong có hiệu lực ở lần chụp sau.

## Build

```
cargo build --release
```

File ra ở `target/release/framex.exe`. Không có tính năng upload ảnh; mọi thứ ở trên máy bạn.
