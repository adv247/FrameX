use super::*;

pub(crate) unsafe fn pixel_at(a: &App) -> (i32, i32, u32, u32, u32) {
    let x = a.cx.max(0).min(a.vw - 1);
    let y = a.cy.max(0).min(a.vh - 1);
    let c = GetPixel(a.base, x, y);
    (x, y, c & 255, (c >> 8) & 255, (c >> 16) & 255)
}
pub(crate) unsafe fn hex_of(a: &App) -> String { let (_, _, r, g, b) = pixel_at(a); format!("#{:02X}{:02X}{:02X}", r, g, b) }
pub(crate) unsafe fn rgb_of(a: &App) -> String { let (_, _, r, g, b) = pixel_at(a); format!("rgb({}, {}, {})", r, g, b) }

unsafe fn magnifier(a: &App) {
    let h = a.back;
    let (x, y, r, g, b) = pixel_at(a);
    let n = 15;
    let z = 9;
    let sz = n * z;
    let mut px = x + 28;
    let mut py = y + 28;
    if px + sz + 4 > a.vw { px = x - 28 - sz; }
    if py + sz + 66 > a.vh { py = y - 28 - sz - 62; }
    px = px.max(2);
    py = py.max(2);
    fill(h, px - 2, py - 2, px + sz + 2, py + sz + 64, BG);
    SetStretchBltMode(h, COLORONCOLOR as _);
    StretchBlt(h, px, py, sz, sz, a.base, x - n / 2, y - n / 2, n, n, SRCCOPY);
    let pen = CreatePen(PS_SOLID, 1, rgb(255, 255, 255));
    let op = SelectObject(h, pen);
    let ob = SelectObject(h, GetStockObject(NULL_BRUSH));
    Rectangle(h, px + 7 * z, py + 7 * z, px + 8 * z + 1, py + 8 * z + 1);
    SelectObject(h, ob);
    SelectObject(h, op);
    DeleteObject(pen);
    fill(h, px + sz - 30, py + sz + 6, px + sz - 6, py + sz + 30, rgb(r as u8, g as u8, b as u8));
    SetTextColor(h, 0xFFFFFF);
    let lines = [format!("#{:02X}{:02X}{:02X}", r, g, b), format!("RGB({}, {}, {})", r, g, b), format!("({}, {})", x + a.vx, y + a.vy)];
    for (i, l) in lines.iter().enumerate() {
        let s = w(l);
        TextOutW(h, px + 6, py + sz + 4 + i as i32 * 18, s.as_ptr(), s.len() as i32 - 1);
    }
}

unsafe fn ruler(a: &App) {
    let h = a.back;
    let pen = CreatePen(PS_SOLID, 1, rgb(0, 200, 255));
    let op = SelectObject(h, pen);
    MoveToEx(h, a.cx - 12, a.cy, null_mut());
    LineTo(h, a.cx + 13, a.cy);
    MoveToEx(h, a.cx, a.cy - 12, null_mut());
    LineTo(h, a.cx, a.cy + 13);
    if a.meas {
        let pen2 = CreatePen(PS_SOLID, 1, rgb(255, 60, 60));
        SelectObject(h, pen2);
        let ob = SelectObject(h, GetStockObject(NULL_BRUSH));
        Rectangle(h, a.sx.min(a.cx), a.sy.min(a.cy), a.sx.max(a.cx) + 1, a.sy.max(a.cy) + 1);
        MoveToEx(h, a.sx, a.sy, null_mut());
        LineTo(h, a.cx, a.cy);
        SelectObject(h, ob);
        SelectObject(h, pen);
        DeleteObject(pen2);
        let (dw, dh) = ((a.cx - a.sx).abs(), (a.cy - a.sy).abs());
        let dist = ((dw * dw + dh * dh) as f64).sqrt();
        let s = w(&format!("W {}   H {}   d {:.1} px", dw, dh, dist));
        let lx = (a.cx + 14).min(a.vw - 230);
        let ly = (a.cy + 14).min(a.vh - 28);
        fill(h, lx, ly, lx + 220, ly + 22, BG);
        SetTextColor(h, 0xFFFFFF);
        TextOutW(h, lx + 6, ly + 3, s.as_ptr(), s.len() as i32 - 1);
    }
    SelectObject(h, op);
    DeleteObject(pen);
}

pub(crate) unsafe fn paint_tool(a: &mut App, hdc: HDC) {
    BitBlt(a.back, 0, 0, a.vw, a.vh, a.base, 0, 0, SRCCOPY);
    let of = SelectObject(a.back, a.font);
    SetBkMode(a.back, TRANSPARENT as _);
    fill(a.back, 16, 16, 560, 46, BG);
    SetTextColor(a.back, 0xFFFFFF);
    let hint = if a.mode == 10 { "Bấm / Enter: copy #HEX  •  R: copy RGB  •  Mũi tên: nhích 1px  •  Esc: thoát" } else { "Kéo để đo pixel  •  Ctrl+C: copy kích thước  •  Esc: thoát" };
    let s = w(hint);
    TextOutW(a.back, 26, 23, s.as_ptr(), s.len() as i32 - 1);
    if a.mode == 10 { magnifier(a); } else { ruler(a); }
    SelectObject(a.back, of);
    BitBlt(hdc, 0, 0, a.vw, a.vh, a.back, 0, 0, SRCCOPY);
}
