use super::*;

static mut BUSY: bool = false;
pub(crate) fn is_busy() -> bool { unsafe { BUSY } }

unsafe fn pump_sleep(ms: u32) {
    let t = std::time::Instant::now();
    while t.elapsed().as_millis() < ms as u128 {
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        Sleep(10);
    }
}

fn flip_rows(px: &[u8], wd: i32, ht: i32) -> Vec<u8> {
    let st = (wd * 4) as usize;
    let mut o = Vec::with_capacity(px.len());
    for r in (0..ht as usize).rev() { o.extend_from_slice(&px[r * st..(r + 1) * st]); }
    o
}

unsafe fn grab(sc: HDC, d: HDC, x: i32, y: i32, wd: i32, ht: i32, flip: bool) -> Vec<u8> {
    BitBlt(d, 0, 0, wd, ht, sc, x, y, SRCCOPY);
    let px = dc_pixels(d, wd, ht);
    if flip { flip_rows(&px, wd, ht) } else { px }
}

fn rows_match(p: &[u8], c: &[u8], st: usize, ht: usize, s: usize, rstep: usize, cstep: usize) -> bool {
    let n = ht - s;
    let mut r = 0;
    while r < n {
        let a = &c[r * st..(r + 1) * st];
        let b = &p[(r + s) * st..(r + s + 1) * st];
        let mut x = 0;
        while x + 4 <= st {
            if a[x..x + 4] != b[x..x + 4] { return false; }
            x += cstep;
        }
        r += rstep;
    }
    true
}

fn find_shift(p: &[u8], c: &[u8], wd: i32, ht: i32, hint: Option<usize>) -> Option<usize> {
    if p == c { return None; }
    let st = (wd * 4) as usize;
    let h = ht as usize;
    if h < 64 { return None; }
    let max_s = h - 32;
    let test = |s: usize| -> bool {
        s >= 1 && s <= max_s && rows_match(p, c, st, h, s, ((h - s) / 64).max(1), 12) && rows_match(p, c, st, h, s, 1, 32)
    };
    if let Some(hs) = hint {
        for d in 0..=40usize {
            if test(hs + d) { return Some(hs + d); }
            if hs > d && test(hs - d) { return Some(hs - d); }
        }
    }
    for s in 8..=max_s { if test(s) { return Some(s); } }
    None
}

pub(crate) unsafe fn ocr_async(px: Vec<u8>, wd: i32, ht: i32) {
    let hm = MAIN as usize;
    balloon("FrameX", "Đang OCR…");
    std::thread::spawn(move || {
        let (k, s) = match crate::ocr::recognize(&px, wd, ht) { Ok(t) => (3usize, t), Err(e) => (4usize, e) };
        PostMessageW(hm as HWND, WM_DONE, k, Box::into_raw(Box::new(s)) as isize);
    });
}

unsafe fn result_menu(wd: i32, ht: i32, px: Vec<u8>) {
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let items: [(u32, &str, u32); 10] = [
        (1, "Lưu nhanh (thư mục mặc định)", 0), (2, "Lưu vào nơi khác…", 0), (3, "Sao chép ảnh", 0), (4, "OCR trích chữ", 0),
        (0, "", 0), (5, "Gửi qua Zalo (sao chép + mở)", 0), (6, "Gửi qua Messenger", 0), (7, "Gửi qua Telegram", 0),
        (0, "", 0), (8, "Bỏ", 0),
    ];
    let id = popup(MAIN, &items, pt.x, pt.y);
    let dir = cfg().save_dir.clone();
    match id {
        1 => {
            let p = std::path::Path::new(&dir).join(format!("Scroll_{}.png", stamp())).display().to_string();
            if write_image(&p, wd, ht, &px) { balloon("FrameX", &format!("Đã lưu: {}", p)); }
        }
        2 => {
            let name = format!("Scroll_{}.png", stamp());
            if let Some(p) = save_dialog(MAIN, &dir, &name) {
                if write_image(&p, wd, ht, &px) { balloon("FrameX", &format!("Đã lưu: {}", p)); }
            }
        }
        3 => { copy_clip(MAIN, wd, ht, &px); balloon("FrameX", "Đã sao chép ảnh cuộn."); }
        4 => { ocr_async(px, wd, ht); }
        5 | 6 | 7 => {
            copy_clip(MAIN, wd, ht, &px);
            let url = match id { 5 => "zalo://", 6 => "https://www.messenger.com/", _ => "tg://" };
            ShellExecuteW(null_mut(), w("open").as_ptr(), w(url).as_ptr(), null(), null(), 1);
            balloon("FrameX", "Đã sao chép ảnh. Dán (Ctrl+V) vào cuộc trò chuyện.");
        }
        _ => {}
    }
}

pub(crate) unsafe fn scroll_capture(x: i32, y: i32, wd: i32, ht: i32, up: bool) {
    BUSY = true;
    balloon("FrameX", "Đang chụp cuộn… nhấn Esc để dừng.");
    pump_sleep(350);
    let (wait, notch) = (cfg().swait, cfg().snotch);
    let sc = GetDC(null_mut());
    let d = mem_dc(sc, wd, ht);
    let st = (wd * 4) as usize;
    let mut prev = grab(sc, d, x, y, wd, ht, up);
    let mut acc = prev.clone();
    let mut total = ht;
    let mut hint: Option<usize> = None;
    for _ in 0..120 {
        if (GetAsyncKeyState(VK_ESCAPE as i32) as u16 & 0x8000) != 0 { break; }
        SetCursorPos(x + wd / 2, y + ht / 2);
        let delta: i32 = if up { 120 * notch } else { -120 * notch };
        mouse_event(MOUSEEVENTF_WHEEL, 0, 0, delta as _, 0);
        pump_sleep(wait);
        let cur = grab(sc, d, x, y, wd, ht, up);
        match find_shift(&prev, &cur, wd, ht, hint) {
            Some(s) => {
                acc.extend_from_slice(&cur[(ht as usize - s) * st..]);
                total += s as i32;
                hint = Some(s);
                prev = cur;
                if total > 40000 { break; }
            }
            None => break,
        }
    }
    free_dc(d);
    ReleaseDC(null_mut(), sc);
    let px = if up { flip_rows(&acc, wd, total) } else { acc };
    BUSY = false;
    result_menu(wd, total, px);
}
