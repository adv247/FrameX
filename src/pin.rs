use super::*;

pub(crate) struct Pin { hw: HWND, dc: HDC, w: i32, h: i32, scale: f32, alpha: u8 }
static mut PINS: Vec<Pin> = Vec::new();
fn pins() -> &'static mut Vec<Pin> { unsafe { &mut *std::ptr::addr_of_mut!(PINS) } }

pub(crate) unsafe fn make_pin(d: HDC, wd: i32, ht: i32, x: i32, y: i32) {
    let hi = GetModuleHandleW(null());
    let cls = w("FrameXPin");
    let hw = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED, cls.as_ptr(), cls.as_ptr(), WS_POPUP | WS_VISIBLE, x, y, wd, ht, null_mut(), null_mut(), hi, null());
    SetLayeredWindowAttributes(hw, 0, 255, 2);
    pins().push(Pin { hw, dc: d, w: wd, h: ht, scale: 1.0, alpha: 255 });
    InvalidateRect(hw, null(), 0);
    SetFocus(hw);
}

pub(crate) unsafe extern "system" fn pinp(hw: HWND, m: u32, wpm: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => 2,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hw, &mut ps);
            if let Some(p) = pins().iter().find(|p| p.hw == hw) {
                let (cw, ch) = ((p.w as f32 * p.scale) as i32, (p.h as f32 * p.scale) as i32);
                SetStretchBltMode(hdc, HALFTONE as _);
                StretchBlt(hdc, 0, 0, cw, ch, p.dc, 0, 0, p.w, p.h, SRCCOPY);
                let pen = CreatePen(PS_SOLID, 1, ACCENT);
                let op = SelectObject(hdc, pen);
                let ob = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                Rectangle(hdc, 0, 0, cw, ch);
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(pen);
            }
            EndPaint(hw, &ps);
            0
        }
        WM_MOUSEWHEEL => {
            let d = (wpm >> 16) as u16 as i16;
            let ctrl = (wpm & 0x8) != 0;
            if let Some(p) = pins().iter_mut().find(|p| p.hw == hw) {
                if ctrl {
                    let na = (p.alpha as i32 + if d > 0 { 25 } else { -25 }).clamp(40, 255);
                    p.alpha = na as u8;
                    SetLayeredWindowAttributes(hw, 0, p.alpha, 2);
                } else {
                    p.scale = (p.scale * if d > 0 { 1.1 } else { 1.0 / 1.1 }).clamp(0.1, 8.0);
                    let mut r: RECT = zeroed();
                    GetWindowRect(hw, &mut r);
                    SetWindowPos(hw, null_mut(), r.left, r.top, (p.w as f32 * p.scale) as i32, (p.h as f32 * p.scale) as i32, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                InvalidateRect(hw, null(), 0);
            }
            0
        }
        WM_NCRBUTTONUP | WM_RBUTTONUP => {
            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            let id = popup(hw, &[(1, "Sao chép ảnh", 0), (2, "Kích thước gốc 100%", 0), (3, "Đóng", 0)], pt.x, pt.y);
            let info = pins().iter().find(|p| p.hw == hw).map(|p| (p.dc, p.w, p.h));
            if let Some((dc, wd, ht)) = info {
                match id {
                    1 => { let px = dc_pixels(dc, wd, ht); copy_clip(hw, wd, ht, &px); }
                    2 => {
                        if let Some(p) = pins().iter_mut().find(|p| p.hw == hw) { p.scale = 1.0; }
                        let mut r: RECT = zeroed();
                        GetWindowRect(hw, &mut r);
                        SetWindowPos(hw, null_mut(), r.left, r.top, wd, ht, SWP_NOZORDER | SWP_NOACTIVATE);
                        InvalidateRect(hw, null(), 0);
                    }
                    3 => { DestroyWindow(hw); }
                    _ => {}
                }
            }
            0
        }
        WM_NCLBUTTONDBLCLK => { DestroyWindow(hw); 0 }
        WM_KEYDOWN => { if wpm as u16 == VK_ESCAPE { DestroyWindow(hw); } 0 }
        WM_DESTROY => {
            if let Some(i) = pins().iter().position(|p| p.hw == hw) { let p = pins().remove(i); free_dc(p.dc); }
            0
        }
        _ => DefWindowProcW(hw, m, wpm, lp),
    }
}
