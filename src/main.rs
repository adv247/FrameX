#![windows_subsystem = "windows"]
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{copy_nonoverlapping, null, null_mut};
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const BW: i32 = 64;
const BH: i32 = 28;
const NB: i32 = 15;
const TW: i32 = BW * NB + 8;
const TH: i32 = BH * 2 + 12;
const X0: i32 = 234;
const BMP_OBJ: u32 = 7;
const WID: [i32; 3] = [2, 4, 6];
const LABELS: [&str; 15] = ["1 Chọn", "2 Bút", "3 Đường", "4 Mũi tên", "5 Khung", "6 Elip", "7 Dạ quang", "8 Chữ", "9 Số", "0 Mờ", "Undo", "Redo", "Copy", "Lưu", "Đóng"];
const fn rgb(r: u8, g: u8, b: u8) -> u32 { r as u32 | (g as u32) << 8 | (b as u32) << 16 }
const COLS: [u32; 7] = [rgb(229, 57, 53), rgb(255, 152, 0), rgb(255, 214, 0), rgb(67, 160, 71), rgb(30, 136, 229), rgb(20, 20, 20), rgb(255, 255, 255)];
const BG: u32 = rgb(34, 34, 38);
const HOVER: u32 = rgb(62, 62, 68);
const ACCENT: u32 = rgb(0, 120, 215);
const WM_TRAY: u32 = WM_APP + 1;
const WM_DONE: u32 = WM_APP + 2;
type R4 = (i32, i32, i32, i32);

// Tool ids: 0 select, 1 pen, 2 line, 3 arrow, 4 rect, 5 ellipse, 6 highlight, 7 text, 8 number, 9 blur
#[derive(Clone)]
struct Shape { t: u8, c: u32, w: i32, x1: i32, y1: i32, x2: i32, y2: i32, pts: Vec<(i32, i32)>, txt: Vec<u16>, n: i32 }

struct App {
    hw: HWND, base: HDC, dim: HDC, back: HDC, font: HFONT,
    vx: i32, vy: i32, vw: i32, vh: i32,
    open: bool, mode: u8, phase: u8, drag: bool, drawing: bool, typing: bool, moving: bool,
    sx: i32, sy: i32, cx: i32, cy: i32, mx: i32, my: i32, hd: i32, hv: i32,
    sel: R4, hov: R4, last: R4,
    tool: u8, col: usize, wi: usize, selsh: Option<usize>,
    shapes: Vec<Shape>, hist: Vec<Vec<Shape>>, fut: Vec<Vec<Shape>>, wins: Vec<R4>,
}
static mut A: App = App {
    hw: null_mut(), base: null_mut(), dim: null_mut(), back: null_mut(), font: null_mut(),
    vx: 0, vy: 0, vw: 0, vh: 0, open: false, mode: 0, phase: 0, drag: false, drawing: false, typing: false, moving: false,
    sx: 0, sy: 0, cx: 0, cy: 0, mx: 0, my: 0, hd: -1, hv: -1, sel: (0, 0, 0, 0), hov: (0, 0, 0, 0), last: (0, 0, 0, 0),
    tool: 4, col: 0, wi: 1, selsh: None,
    shapes: Vec::new(), hist: Vec::new(), fut: Vec::new(), wins: Vec::new(),
};
fn app() -> &'static mut App { unsafe { &mut *std::ptr::addr_of_mut!(A) } }

struct Cfg { save_dir: String, delay: u32, cursor: bool, fw: i32, fh: i32, ffmpeg: String, fps: u32, audio: String }
static mut C: Cfg = Cfg { save_dir: String::new(), delay: 0, cursor: true, fw: 800, fh: 600, ffmpeg: String::new(), fps: 20, audio: String::new() };
fn cfg() -> &'static mut Cfg { unsafe { &mut *std::ptr::addr_of_mut!(C) } }
static mut MAIN: HWND = null_mut();
static mut REC: Option<(std::process::Child, String)> = None;
fn rec() -> &'static mut Option<(std::process::Child, String)> { unsafe { &mut *std::ptr::addr_of_mut!(REC) } }

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn exe_dir() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_default() }
fn ini_path() -> std::path::PathBuf { exe_dir().join("framex.ini") }

const DEFAULT_INI: &str = "# FrameX - cau hinh. Sua xong luu lai, co hieu luc o lan chup tiep theo.
# Thu muc luu anh/video (de trong = thu muc Screenshots canh FrameX.exe)
save_dir=
delay_ms=0
include_cursor=1
fixed_width=800
fixed_height=600
# Quay man hinh can ffmpeg.exe (de canh FrameX.exe hoac khai bao duong dan o day)
ffmpeg=
fps=20
# Ten thiet bi audio dshow, vi du: Stereo Mix (Realtek Audio). De trong = khong thu am
audio=
";
fn load_cfg() {
    let p = ini_path();
    if !p.exists() { let _ = std::fs::write(&p, DEFAULT_INI); }
    let c = cfg();
    *c = Cfg { save_dir: String::new(), delay: 0, cursor: true, fw: 800, fh: 600, ffmpeg: String::new(), fps: 20, audio: String::new() };
    let txt = std::fs::read_to_string(&p).unwrap_or_default();
    for l in txt.lines() {
        let l = l.trim();
        if l.starts_with('#') { continue; }
        if let Some((k, v)) = l.split_once('=') {
            let v = v.trim().to_string();
            match k.trim() {
                "save_dir" => c.save_dir = v,
                "delay_ms" => c.delay = v.parse().unwrap_or(0),
                "include_cursor" => c.cursor = v != "0",
                "fixed_width" => c.fw = v.parse().unwrap_or(800),
                "fixed_height" => c.fh = v.parse().unwrap_or(600),
                "ffmpeg" => c.ffmpeg = v,
                "fps" => c.fps = v.parse().unwrap_or(20),
                "audio" => c.audio = v,
                _ => {}
            }
        }
    }
    if c.save_dir.is_empty() { c.save_dir = exe_dir().join("Screenshots").display().to_string(); }
}

// ---------- GDI helpers ----------
unsafe fn mem_dc(sc: HDC, wd: i32, ht: i32) -> HDC {
    let d = CreateCompatibleDC(sc);
    let b = CreateCompatibleBitmap(sc, wd, ht);
    SelectObject(d, b);
    d
}
unsafe fn free_dc(d: HDC) {
    if d.is_null() { return; }
    let bm = GetCurrentObject(d, BMP_OBJ);
    DeleteDC(d);
    DeleteObject(bm);
}
unsafe fn fill(h: HDC, l: i32, t: i32, r: i32, b: i32, c: u32) {
    let br = CreateSolidBrush(c);
    let rc = RECT { left: l, top: t, right: r, bottom: b };
    FillRect(h, &rc, br);
    DeleteObject(br);
}
unsafe fn alpha(h: HDC, l: i32, t: i32, r: i32, b: i32, c: u32, a: u8) {
    if r <= l || b <= t { return; }
    let m = mem_dc(h, 1, 1);
    SetPixel(m, 0, 0, c);
    let bf = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: a, AlphaFormat: 0 };
    AlphaBlend(h, l, t, r - l, b - t, m, 0, 0, 1, 1, bf);
    free_dc(m);
}
unsafe fn mkfont(sz: i32, face: &str) -> HFONT { CreateFontW(-sz, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 4, 0, w(face).as_ptr()) }

fn bbox(s: &Shape) -> R4 {
    let (l, t, r, b) = match s.t {
        1 => {
            let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            for &(x, y) in &s.pts { l = l.min(x); t = t.min(y); r = r.max(x); b = b.max(y); }
            (l, t, r, b)
        }
        7 => { let sz = 10 + 3 * s.w; (s.x1, s.y1, s.x1 + (s.txt.len() as i32 + 1) * sz * 6 / 10, s.y1 + sz * 14 / 10) }
        8 => { let rd = 10 + 2 * s.w; (s.x1 - rd, s.y1 - rd, s.x1 + rd, s.y1 + rd) }
        _ => (s.x1.min(s.x2), s.y1.min(s.y2), s.x1.max(s.x2), s.y1.max(s.y2)),
    };
    (l - 5, t - 5, r + 5, b + 5)
}

unsafe fn draw(h: HDC, s: &Shape, ox: i32, oy: i32, base: HDC, caret: bool) {
    let (x1, y1, x2, y2) = (s.x1 + ox, s.y1 + oy, s.x2 + ox, s.y2 + oy);
    let (l, r, t, b) = (x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2));
    match s.t {
        1..=5 => {
            let pen = CreatePen(PS_SOLID, s.w, s.c);
            let br = CreateSolidBrush(s.c);
            let op = SelectObject(h, pen);
            let ob = SelectObject(h, GetStockObject(NULL_BRUSH));
            match s.t {
                1 => {
                    let p: Vec<POINT> = s.pts.iter().map(|&(x, y)| POINT { x: x + ox, y: y + oy }).collect();
                    if p.len() > 1 { Polyline(h, p.as_ptr(), p.len() as i32); }
                }
                2 => { MoveToEx(h, x1, y1, null_mut()); LineTo(h, x2, y2); }
                3 => {
                    MoveToEx(h, x1, y1, null_mut()); LineTo(h, x2, y2);
                    let a = ((y2 - y1) as f64).atan2((x2 - x1) as f64);
                    let hl = (10 + 3 * s.w) as f64;
                    let p = [
                        POINT { x: x2, y: y2 },
                        POINT { x: x2 - (hl * (a - 0.45).cos()) as i32, y: y2 - (hl * (a - 0.45).sin()) as i32 },
                        POINT { x: x2 - (hl * (a + 0.45).cos()) as i32, y: y2 - (hl * (a + 0.45).sin()) as i32 },
                    ];
                    SelectObject(h, br);
                    Polygon(h, p.as_ptr(), 3);
                }
                4 => { Rectangle(h, l, t, r, b); }
                _ => { Ellipse(h, l, t, r, b); }
            }
            SelectObject(h, ob);
            SelectObject(h, op);
            DeleteObject(pen);
            DeleteObject(br);
        }
        6 => alpha(h, l, t, r, b, s.c, 100),
        7 => {
            let f = mkfont(10 + 3 * s.w, "Segoe UI");
            let of = SelectObject(h, f);
            SetBkMode(h, TRANSPARENT as _);
            SetTextColor(h, s.c);
            let mut tx = s.txt.clone();
            if caret { tx.push('|' as u16); }
            TextOutW(h, x1, y1, tx.as_ptr(), tx.len() as i32);
            SelectObject(h, of);
            DeleteObject(f);
        }
        8 => {
            let rad = 10 + 2 * s.w;
            let pen = CreatePen(PS_SOLID, 1, s.c);
            let br = CreateSolidBrush(s.c);
            let op = SelectObject(h, pen);
            let ob = SelectObject(h, br);
            Ellipse(h, x1 - rad, y1 - rad, x1 + rad, y1 + rad);
            SelectObject(h, ob);
            SelectObject(h, op);
            DeleteObject(pen);
            DeleteObject(br);
            let f = mkfont(rad + rad / 5, "Segoe UI");
            let of = SelectObject(h, f);
            SetBkMode(h, TRANSPARENT as _);
            SetTextColor(h, if s.c == COLS[6] || s.c == COLS[2] { 0 } else { 0xFFFFFF });
            let tx = w(&s.n.to_string());
            let mut rc = RECT { left: x1 - rad, top: y1 - rad, right: x1 + rad, bottom: y1 + rad };
            DrawTextW(h, tx.as_ptr(), -1, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(h, of);
            DeleteObject(f);
        }
        _ => {
            let (bw, bh) = ((r - l).max(1), (b - t).max(1));
            let k = 8;
            let (sw, sh) = (bw / k + 1, bh / k + 1);
            let tmp = mem_dc(base, sw, sh);
            SetStretchBltMode(tmp, HALFTONE as _);
            StretchBlt(tmp, 0, 0, sw, sh, base, l - ox, t - oy, bw, bh, SRCCOPY);
            SetStretchBltMode(h, COLORONCOLOR as _);
            StretchBlt(h, l, t, bw, bh, tmp, 0, 0, sw, sh, SRCCOPY);
            free_dc(tmp);
        }
    }
}

fn cur_sel(a: &App) -> R4 {
    if a.phase > 0 { return a.sel; }
    if a.mode == 3 || a.mode == 4 { return a.hov; }
    if a.drag { return (a.sx.min(a.cx), a.sy.min(a.cy), a.sx.max(a.cx), a.sy.max(a.cy)); }
    (0, 0, 0, 0)
}
fn tb_pos(a: &App) -> (i32, i32) {
    let (_, t, r, b) = a.sel;
    let tx = (r - TW).max(0).min((a.vw - TW).max(0));
    let mut ty = b + 8;
    if ty + TH > a.vh { ty = t - TH - 8; }
    if ty < 0 { ty = b - TH - 8; }
    (tx, ty.max(0))
}
fn in_tb(a: &App, x: i32, y: i32) -> bool {
    let (tx, ty) = tb_pos(a);
    x >= tx && x < tx + TW && y >= ty && y < ty + TH
}
fn handles(s: R4) -> [(i32, i32); 8] {
    let (l, t, r, b) = s;
    let (mx, my) = ((l + r) / 2, (t + b) / 2);
    [(l, t), (mx, t), (r, t), (r, my), (r, b), (mx, b), (l, b), (l, my)]
}
fn hit_handle(a: &App, x: i32, y: i32) -> Option<i32> {
    handles(a.sel).iter().position(|&(hx, hy)| (x - hx).abs() <= 7 && (y - hy).abs() <= 7).map(|i| i as i32)
}
unsafe fn inval(a: &App) { InvalidateRect(a.hw, null(), 0); }

unsafe fn toolbar(a: &App) {
    let h = a.back;
    let (tx, ty) = tb_pos(a);
    fill(h, tx - 1, ty - 1, tx + TW + 1, ty + TH + 1, rgb(80, 80, 88));
    fill(h, tx, ty, tx + TW, ty + TH, BG);
    let of = SelectObject(h, a.font);
    SetBkMode(h, TRANSPARENT as _);
    SetTextColor(h, rgb(235, 235, 235));
    for i in 0..NB {
        let mut r = RECT { left: tx + 4 + i * BW, top: ty + 4, right: tx + 4 + (i + 1) * BW - 2, bottom: ty + 4 + BH };
        if i < 10 && i == a.tool as i32 { fill(h, r.left, r.top, r.right, r.bottom, ACCENT); }
        else if i == a.hv { fill(h, r.left, r.top, r.right, r.bottom, HOVER); }
        let s = w(LABELS[i as usize]);
        DrawTextW(h, s.as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    let y = ty + 8 + BH;
    for c in 0..7 {
        let x = tx + 8 + c * 30;
        let on = c as usize == a.col;
        let pen = CreatePen(PS_SOLID, if on { 3 } else { 1 }, if on { rgb(0, 170, 255) } else { rgb(120, 120, 128) });
        let br = CreateSolidBrush(COLS[c as usize]);
        let op = SelectObject(h, pen);
        let ob = SelectObject(h, br);
        Ellipse(h, x, y, x + 20, y + 20);
        SelectObject(h, ob);
        SelectObject(h, op);
        DeleteObject(pen);
        DeleteObject(br);
    }
    for k in 0..3 {
        let x = tx + X0 + k * 30;
        if k as usize == a.wi { fill(h, x, y - 2, x + 28, y + 22, ACCENT); }
        let d = WID[k as usize] + 3;
        let br = CreateSolidBrush(rgb(240, 240, 240));
        let ob = SelectObject(h, br);
        Ellipse(h, x + 14 - d, y + 10 - d, x + 14 + d, y + 10 + d);
        SelectObject(h, ob);
        DeleteObject(br);
    }
    SetTextColor(h, rgb(150, 150, 158));
    let mut r = RECT { left: tx + X0 + 100, top: y, right: tx + TW - 4, bottom: y + 20 };
    let s = w("Enter: copy   Ctrl+S: lưu   Ctrl+Z/Y   Del: xoá   Lăn chuột: nét   Kéo viền: cắt   Esc: thoát");
    DrawTextW(h, s.as_ptr(), -1, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    SelectObject(h, of);
}

unsafe fn paint(a: &mut App, hdc: HDC) {
    let (vw, vh) = (a.vw, a.vh);
    BitBlt(a.back, 0, 0, vw, vh, a.dim, 0, 0, SRCCOPY);
    let of = SelectObject(a.back, a.font);
    SetBkMode(a.back, TRANSPARENT as _);
    if a.phase == 0 && !a.drag {
        fill(a.back, 16, 16, 430, 46, BG);
        SetTextColor(a.back, 0xFFFFFF);
        let m = match a.mode { 3 => "Rê chuột chọn cửa sổ, bấm để chụp  •  Esc: thoát", 4 => "Bấm để đặt vùng cố định  •  Esc: thoát", 5 => "Kéo chọn vùng cần QUAY  •  Esc: thoát", _ => "Kéo chuột để chọn vùng chụp  •  Esc: thoát" };
        let s = w(m);
        TextOutW(a.back, 26, 23, s.as_ptr(), s.len() as i32 - 1);
    }
    let (l, t, r, b) = cur_sel(a);
    if r > l && b > t {
        BitBlt(a.back, l, t, r - l, b - t, a.base, l, t, SRCCOPY);
        SaveDC(a.back);
        IntersectClipRect(a.back, l, t, r, b);
        let n = a.shapes.len();
        for (i, s) in a.shapes.iter().enumerate() { draw(a.back, s, 0, 0, a.base, a.typing && i + 1 == n); }
        if a.tool == 0 {
            if let Some(s) = a.selsh.and_then(|i| a.shapes.get(i)) {
                let (bl, bt, br, bb) = bbox(s);
                let pen = CreatePen(PS_DASH, 1, ACCENT);
                let op = SelectObject(a.back, pen);
                let ob = SelectObject(a.back, GetStockObject(NULL_BRUSH));
                Rectangle(a.back, bl, bt, br, bb);
                SelectObject(a.back, ob);
                SelectObject(a.back, op);
                DeleteObject(pen);
            }
        }
        RestoreDC(a.back, -1);
        let pen = CreatePen(PS_SOLID, 2, ACCENT);
        let op = SelectObject(a.back, pen);
        let ob = SelectObject(a.back, GetStockObject(NULL_BRUSH));
        Rectangle(a.back, l - 1, t - 1, r + 1, b + 1);
        SelectObject(a.back, ob);
        SelectObject(a.back, op);
        DeleteObject(pen);
        if a.phase == 1 {
            for (hx, hy) in handles(a.sel) { fill(a.back, hx - 5, hy - 5, hx + 5, hy + 5, ACCENT); fill(a.back, hx - 3, hy - 3, hx + 3, hy + 3, 0xFFFFFF); }
        }
        let s = w(&format!("{} × {}", r - l, b - t));
        let ly = if t > 28 { t - 26 } else { t + 6 };
        fill(a.back, l, ly, l + 92, ly + 20, BG);
        SetTextColor(a.back, 0xFFFFFF);
        TextOutW(a.back, l + 6, ly + 2, s.as_ptr(), s.len() as i32 - 1);
    }
    SelectObject(a.back, of);
    if a.phase == 1 { toolbar(a); }
    BitBlt(hdc, 0, 0, vw, vh, a.back, 0, 0, SRCCOPY);
}

// ---------- output ----------
unsafe fn render(a: &App) -> (i32, i32, Vec<u8>) {
    let (l, t, r, b) = a.sel;
    let (wd, ht) = (r - l, b - t);
    let d = mem_dc(a.base, wd, ht);
    BitBlt(d, 0, 0, wd, ht, a.base, l, t, SRCCOPY);
    for s in &a.shapes { draw(d, s, -l, -t, a.base, false); }
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = 40;
    bi.bmiHeader.biWidth = wd;
    bi.bmiHeader.biHeight = -ht;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    let mut px = vec![0u8; (wd * ht * 4) as usize];
    GetDIBits(d, GetCurrentObject(d, BMP_OBJ), 0, ht as u32, px.as_mut_ptr() as _, &mut bi, DIB_RGB_COLORS);
    free_dc(d);
    (wd, ht, px)
}
unsafe fn copy_clip(hw: HWND, wd: i32, ht: i32, px: &[u8]) {
    let mut hd: BITMAPINFOHEADER = zeroed();
    hd.biSize = 40; hd.biWidth = wd; hd.biHeight = ht; hd.biPlanes = 1; hd.biBitCount = 32;
    let g = GlobalAlloc(GMEM_MOVEABLE, 40 + px.len());
    let p = GlobalLock(g) as *mut u8;
    copy_nonoverlapping(&hd as *const _ as *const u8, p, 40);
    let st = (wd * 4) as usize;
    for y in 0..ht as usize {
        let src = &px[(ht as usize - 1 - y) * st..][..st];
        let dst = p.add(40 + y * st);
        copy_nonoverlapping(src.as_ptr(), dst, st);
        for x in 0..wd as usize { *dst.add(x * 4 + 3) = 255; }
    }
    GlobalUnlock(g);
    if OpenClipboard(hw) != 0 { EmptyClipboard(); SetClipboardData(8, g); CloseClipboard(); }
}
fn crc(d: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in d { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; } }
    !c
}
fn chunk(o: &mut Vec<u8>, t: &[u8; 4], d: &[u8]) {
    o.extend((d.len() as u32).to_be_bytes());
    let s = o.len();
    o.extend(t);
    o.extend(d);
    let c = crc(&o[s..]);
    o.extend(c.to_be_bytes());
}
fn png(wd: u32, ht: u32, px: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((wd * ht * 3 + ht) as usize);
    for y in 0..ht as usize {
        raw.push(0);
        for x in 0..wd as usize { let i = (y * wd as usize + x) * 4; raw.extend([px[i + 2], px[i + 1], px[i]]); }
    }
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6);
    let mut o = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut ih = Vec::new();
    ih.extend(wd.to_be_bytes());
    ih.extend(ht.to_be_bytes());
    ih.extend([8, 2, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &ih);
    chunk(&mut o, b"IDAT", &z);
    chunk(&mut o, b"IEND", &[]);
    o
}
fn stamp() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

// ---------- tray / notify ----------
unsafe fn nid() -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = zeroed();
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = MAIN;
    n.uID = 1;
    n
}
fn put<const N: usize>(d: &mut [u16; N], s: &str) { for (i, c) in s.encode_utf16().take(N - 1).enumerate() { d[i] = c; } }
unsafe fn balloon(t: &str, m: &str) {
    let mut n = nid();
    n.uFlags = NIF_INFO;
    put(&mut n.szInfoTitle, t);
    put(&mut n.szInfo, m);
    n.dwInfoFlags = NIIF_INFO;
    Shell_NotifyIconW(NIM_MODIFY, &n);
}
unsafe fn autorun(toggle: bool) -> bool {
    let mut k: HKEY = null_mut();
    let sub = w("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE | KEY_QUERY_VALUE, &mut k) != 0 { return false; }
    let n = w("FrameX");
    let on = RegQueryValueExW(k, n.as_ptr(), null(), null_mut(), null_mut(), null_mut()) == 0;
    let res = if toggle {
        if on { RegDeleteValueW(k, n.as_ptr()); false } else {
            let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
            let p = w(&format!("\"{}\"", exe));
            RegSetValueExW(k, n.as_ptr(), 0, REG_SZ, p.as_ptr() as *const u8, (p.len() * 2) as u32);
            true
        }
    } else { on };
    RegCloseKey(k);
    res
}

// ---------- recording via ffmpeg gdigrab ----------
unsafe fn start_record(x: i32, y: i32, wd: i32, ht: i32) {
    use std::os::windows::process::CommandExt;
    let c = cfg();
    let (wd, ht) = (wd & !1, ht & !1);
    let _ = std::fs::create_dir_all(&c.save_dir);
    let out = format!("{}\\Record_{}.mp4", c.save_dir, stamp());
    let exe = if !c.ffmpeg.is_empty() { c.ffmpeg.clone() } else if exe_dir().join("ffmpeg.exe").exists() { exe_dir().join("ffmpeg.exe").display().to_string() } else { "ffmpeg".into() };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["-y", "-f", "gdigrab", "-framerate", &c.fps.to_string(), "-draw_mouse", if c.cursor { "1" } else { "0" },
        "-offset_x", &x.to_string(), "-offset_y", &y.to_string(), "-video_size", &format!("{}x{}", wd, ht), "-i", "desktop"]);
    if !c.audio.is_empty() { cmd.args(["-f", "dshow", "-i", &format!("audio={}", c.audio), "-c:a", "aac"]); }
    cmd.args(["-c:v", "libx264", "-preset", "ultrafast", "-crf", "26", "-pix_fmt", "yuv420p", &out]);
    cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).creation_flags(0x08000000);
    match cmd.spawn() {
        Ok(ch) => { *rec() = Some((ch, out)); balloon("FrameX", "Đang quay… Nhấn Ctrl+Alt+R để dừng."); }
        Err(_) => balloon("FrameX", "Không tìm thấy ffmpeg.exe. Đặt cạnh FrameX.exe hoặc khai báo trong framex.ini."),
    }
}
unsafe fn stop_record() {
    if let Some((mut ch, path)) = rec().take() {
        let hm = MAIN as usize;
        std::thread::spawn(move || {
            use std::io::Write;
            if let Some(mut si) = ch.stdin.take() { let _ = si.write_all(b"q"); let _ = si.flush(); }
            let _ = ch.wait();
            PostMessageW(hm as HWND, WM_DONE, 2, Box::into_raw(Box::new(path)) as isize);
        });
    }
}

// ---------- capture start ----------
unsafe fn wrect(h: HWND) -> Option<R4> {
    let a = app();
    let mut r: RECT = zeroed();
    if DwmGetWindowAttribute(h, 9, &mut r as *mut _ as *mut c_void, size_of::<RECT>() as u32) != 0 {
        if GetWindowRect(h, &mut r) == 0 { return None; }
    }
    let (l, t, rr, b) = ((r.left - a.vx).max(0), (r.top - a.vy).max(0), (r.right - a.vx).min(a.vw), (r.bottom - a.vy).min(a.vh));
    if rr - l > 4 && b - t > 4 { Some((l, t, rr, b)) } else { None }
}
unsafe extern "system" fn enum_cb(h: HWND, _: LPARAM) -> BOOL {
    if IsWindowVisible(h) != 0 && IsIconic(h) == 0 {
        let mut cl: u32 = 0;
        DwmGetWindowAttribute(h, 13, &mut cl as *mut _ as *mut c_void, 4);
        if cl == 0 { if let Some(r) = wrect(h) { app().wins.push(r); } }
    }
    1
}
unsafe fn start_capture(mode: u8, menu: bool) {
    let a = app();
    if a.open { return; }
    if mode == 5 && rec().is_some() { stop_record(); return; }
    load_cfg();
    let fg = GetForegroundWindow();
    Sleep(cfg().delay + if menu { 200 } else { 0 });
    a.vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    a.vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    a.vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    a.vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    let sc = GetDC(null_mut());
    a.base = mem_dc(sc, a.vw, a.vh);
    BitBlt(a.base, 0, 0, a.vw, a.vh, sc, a.vx, a.vy, SRCCOPY | CAPTUREBLT);
    if cfg().cursor {
        let mut ci: CURSORINFO = zeroed();
        ci.cbSize = size_of::<CURSORINFO>() as u32;
        if GetCursorInfo(&mut ci) != 0 && ci.flags == 1 {
            let mut ii: ICONINFO = zeroed();
            if GetIconInfo(ci.hCursor, &mut ii) != 0 {
                DrawIconEx(a.base, ci.ptScreenPos.x - a.vx - ii.xHotspot as i32, ci.ptScreenPos.y - a.vy - ii.yHotspot as i32, ci.hCursor, 0, 0, 0, null_mut(), DI_NORMAL);
                if !ii.hbmMask.is_null() { DeleteObject(ii.hbmMask); }
                if !ii.hbmColor.is_null() { DeleteObject(ii.hbmColor); }
            }
        }
    }
    a.dim = mem_dc(sc, a.vw, a.vh);
    BitBlt(a.dim, 0, 0, a.vw, a.vh, a.base, 0, 0, SRCCOPY);
    alpha(a.dim, 0, 0, a.vw, a.vh, 0, 120);
    a.back = mem_dc(sc, a.vw, a.vh);
    ReleaseDC(null_mut(), sc);
    a.font = mkfont(14, "Segoe UI");
    a.mode = mode; a.phase = 0; a.drag = false; a.drawing = false; a.typing = false; a.moving = false; a.hd = -1; a.hv = -1;
    a.shapes.clear(); a.hist.clear(); a.fut.clear(); a.wins.clear(); a.selsh = None; a.hov = (0, 0, 0, 0); a.sel = (0, 0, 0, 0);
    match mode {
        1 => { a.sel = (0, 0, a.vw, a.vh); a.phase = 1; }
        2 => { if let Some(r) = wrect(fg) { a.sel = r; a.phase = 1; } else { a.mode = 0; } }
        3 => { EnumWindows(Some(enum_cb), 0); }
        6 => {
            let (l, t, r, b) = a.last;
            if r > l && b > t { a.sel = (l - a.vx, t - a.vy, r - a.vx, b - a.vy); a.phase = 1; }
            a.mode = 0;
        }
        8 => {
            let (x, y, wd, ht) = (a.vx, a.vy, a.vw, a.vh);
            free_dc(a.base); free_dc(a.dim); free_dc(a.back); DeleteObject(a.font);
            a.base = null_mut(); a.dim = null_mut(); a.back = null_mut(); a.font = null_mut();
            start_record(x, y, wd, ht);
            return;
        }
        _ => {}
    }
    a.open = true;
    let hi = GetModuleHandleW(null());
    let cls = w("FrameX");
    let hw = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, cls.as_ptr(), cls.as_ptr(), WS_POPUP | WS_VISIBLE, a.vx, a.vy, a.vw, a.vh, null_mut(), null_mut(), hi, null());
    a.hw = hw;
    SetForegroundWindow(hw);
    SetFocus(hw);
}

// ---------- editor logic ----------
unsafe fn snap(a: &mut App) { a.hist.push(a.shapes.clone()); a.fut.clear(); }
unsafe fn commit(a: &mut App) {
    if a.typing {
        a.typing = false;
        if a.shapes.last().map_or(false, |s| s.txt.is_empty()) { a.shapes.pop(); a.hist.pop(); }
        inval(a);
    }
}
unsafe fn finish(a: &mut App, save: bool) {
    commit(a);
    let (wd, ht, px) = render(a);
    copy_clip(a.hw, wd, ht, &px);
    a.last = (a.sel.0 + a.vx, a.sel.1 + a.vy, a.sel.2 + a.vx, a.sel.3 + a.vy);
    if save {
        let dir = cfg().save_dir.clone();
        let _ = std::fs::create_dir_all(&dir);
        let path = format!("{}\\Screenshot_{}.png", dir, stamp());
        let _ = std::fs::write(&path, png(wd as u32, ht as u32, &px));
        balloon("FrameX", &format!("Đã lưu: {}", path));
    }
    DestroyWindow(a.hw);
}
unsafe fn act(a: &mut App, i: i32) {
    commit(a);
    match i {
        0..=9 => { a.tool = i as u8; if i != 0 { a.selsh = None; } }
        10 => { if let Some(h) = a.hist.pop() { a.fut.push(std::mem::replace(&mut a.shapes, h)); a.selsh = None; } }
        11 => { if let Some(h) = a.fut.pop() { a.hist.push(std::mem::replace(&mut a.shapes, h)); a.selsh = None; } }
        12 => return finish(a, false),
        13 => return finish(a, true),
        _ => { DestroyWindow(a.hw); return; }
    }
    inval(a);
}
fn tb_index(a: &App, x: i32, y: i32) -> i32 {
    let (tx, ty) = tb_pos(a);
    let (lx, ly) = (x - tx, y - ty);
    if lx < 4 || ly < 4 || ly >= BH + 6 || x >= tx + TW { return -1; }
    let i = (lx - 4) / BW;
    if i < NB { i } else { -1 }
}
unsafe fn tb_click(a: &mut App, x: i32, y: i32) {
    let (tx, ty) = tb_pos(a);
    let (lx, ly) = (x - tx, y - ty);
    if ly < BH + 6 {
        let i = tb_index(a, x, y);
        if i >= 0 { act(a, i); return; }
    } else if lx >= X0 {
        let k = (lx - X0) / 30;
        if k < 3 { a.wi = k as usize; }
    } else if lx >= 8 {
        let c = (lx - 8) / 30;
        if c < 7 { a.col = c as usize; }
    }
    inval(a);
}
fn find_shape(a: &App, x: i32, y: i32, only: Option<u8>) -> Option<usize> {
    a.shapes.iter().rposition(|s| { let (bl, bt, br, bb) = bbox(s); only.map_or(true, |t| s.t == t) && x >= bl && x <= br && y >= bt && y <= bb })
}
unsafe fn down(a: &mut App, x: i32, y: i32) {
    if a.phase == 0 {
        if a.mode == 3 || a.mode == 4 {
            let (l, t, r, b) = a.hov;
            if r > l && b > t { a.sel = a.hov; a.phase = 1; inval(a); }
            return;
        }
        a.drag = true; a.sx = x; a.sy = y; a.cx = x; a.cy = y;
        SetCapture(a.hw);
        return;
    }
    if in_tb(a, x, y) { tb_click(a, x, y); return; }
    if let Some(i) = hit_handle(a, x, y) { commit(a); a.hd = i; SetCapture(a.hw); return; }
    let (l, t, r, b) = a.sel;
    if x < l || x >= r || y < t || y >= b { return; }
    commit(a);
    if a.tool == 0 {
        a.selsh = find_shape(a, x, y, None);
        if a.selsh.is_some() { snap(a); a.moving = true; a.mx = x; a.my = y; SetCapture(a.hw); }
        inval(a);
        return;
    }
    if a.tool == 7 {
        if let Some(i) = find_shape(a, x, y, Some(7)) {
            snap(a);
            let s = a.shapes.remove(i);
            a.shapes.push(s);
            a.typing = true;
            inval(a);
            return;
        }
    }
    snap(a);
    let mut s = Shape { t: a.tool, c: COLS[a.col], w: WID[a.wi], x1: x, y1: y, x2: x, y2: y, pts: vec![(x, y)], txt: vec![], n: 0 };
    match a.tool {
        7 => { a.typing = true; a.shapes.push(s); }
        8 => { s.n = a.shapes.iter().filter(|q| q.t == 8).count() as i32 + 1; a.shapes.push(s); }
        _ => { a.drawing = true; a.shapes.push(s); SetCapture(a.hw); }
    }
    inval(a);
}
unsafe fn mv(a: &mut App, x: i32, y: i32) {
    if a.phase == 0 && a.mode == 3 {
        a.hov = a.wins.iter().find(|r| x >= r.0 && x < r.2 && y >= r.1 && y < r.3).copied().unwrap_or((0, 0, 0, 0));
        inval(a);
    } else if a.phase == 0 && a.mode == 4 {
        let (fw, fh) = (cfg().fw.min(a.vw), cfg().fh.min(a.vh));
        let l = x.min(a.vw - fw).max(0);
        let t = y.min(a.vh - fh).max(0);
        a.hov = (l, t, l + fw, t + fh);
        inval(a);
    } else if a.drag { a.cx = x; a.cy = y; inval(a); }
    else if a.hd >= 0 {
        let (mut l, mut t, mut r, mut b) = a.sel;
        let (x, y) = (x.max(0).min(a.vw), y.max(0).min(a.vh));
        match a.hd { 0 => { l = x; t = y; } 1 => t = y, 2 => { r = x; t = y; } 3 => r = x, 4 => { r = x; b = y; } 5 => b = y, 6 => { l = x; b = y; } _ => l = x }
        l = l.max(0).min(r - 8); t = t.max(0).min(b - 8);
        r = r.min(a.vw).max(l + 8); b = b.min(a.vh).max(t + 8);
        a.sel = (l, t, r, b);
        inval(a);
    } else if a.moving {
        let (dx, dy) = (x - a.mx, y - a.my);
        a.mx = x; a.my = y;
        if let Some(i) = a.selsh {
            if let Some(s) = a.shapes.get_mut(i) {
                s.x1 += dx; s.x2 += dx; s.y1 += dy; s.y2 += dy;
                for p in s.pts.iter_mut() { p.0 += dx; p.1 += dy; }
            }
        }
        inval(a);
    } else if a.drawing {
        let shift = GetKeyState(VK_SHIFT as i32) < 0;
        if let Some(s) = a.shapes.last_mut() {
            let (mut nx, mut ny) = (x, y);
            let (dx, dy) = (x - s.x1, y - s.y1);
            if shift {
                match s.t {
                    2 | 3 => {
                        let step = std::f64::consts::FRAC_PI_4;
                        let q = ((dy as f64).atan2(dx as f64) / step).round() * step;
                        let d = ((dx * dx + dy * dy) as f64).sqrt();
                        nx = s.x1 + (d * q.cos()) as i32;
                        ny = s.y1 + (d * q.sin()) as i32;
                    }
                    4 | 5 | 6 | 9 => {
                        let m = dx.abs().max(dy.abs());
                        nx = s.x1 + m * if dx < 0 { -1 } else { 1 };
                        ny = s.y1 + m * if dy < 0 { -1 } else { 1 };
                    }
                    _ => {}
                }
            }
            s.x2 = nx; s.y2 = ny;
            if s.t == 1 { s.pts.push((x, y)); }
        }
        inval(a);
    } else if a.phase == 1 {
        let hv = if in_tb(a, x, y) { tb_index(a, x, y) } else { -1 };
        if hv != a.hv { a.hv = hv; inval(a); }
    }
}
unsafe fn up(a: &mut App, x: i32, y: i32) {
    if a.drag {
        a.drag = false; a.cx = x; a.cy = y;
        ReleaseCapture();
        let (l, t, r, b) = (a.sx.min(x), a.sy.min(y), a.sx.max(x), a.sy.max(y));
        if r - l > 4 && b - t > 4 {
            if a.mode == 5 {
                let (ax, ay) = (l + a.vx, t + a.vy);
                DestroyWindow(a.hw);
                Sleep(250);
                start_record(ax, ay, r - l, b - t);
                return;
            }
            a.sel = (l, t, r, b);
            a.phase = 1;
        }
        inval(a);
    } else if a.hd >= 0 {
        a.hd = -1;
        ReleaseCapture();
        inval(a);
    } else if a.moving {
        a.moving = false;
        ReleaseCapture();
    } else if a.drawing {
        a.drawing = false;
        ReleaseCapture();
        let tiny = a.shapes.last().map_or(false, |s| s.t != 1 && (s.x2 - s.x1).abs() < 3 && (s.y2 - s.y1).abs() < 3);
        if tiny { a.shapes.pop(); a.hist.pop(); }
        inval(a);
    }
}
unsafe fn cursor_at(a: &App, x: i32, y: i32) -> PCWSTR {
    if a.phase == 0 { return IDC_CROSS; }
    if in_tb(a, x, y) { return IDC_ARROW; }
    if let Some(i) = hit_handle(a, x, y) {
        return match i { 0 | 4 => IDC_SIZENWSE, 2 | 6 => IDC_SIZENESW, 1 | 5 => IDC_SIZENS, _ => IDC_SIZEWE };
    }
    let (l, t, r, b) = a.sel;
    if x < l || x >= r || y < t || y >= b { return IDC_ARROW; }
    match a.tool {
        0 => if find_shape(a, x, y, None).is_some() { IDC_SIZEALL } else { IDC_ARROW },
        7 => IDC_IBEAM,
        _ => IDC_CROSS,
    }
}

unsafe extern "system" fn wp(hw: HWND, m: u32, wpm: WPARAM, lp: LPARAM) -> LRESULT {
    let a = app();
    let x = (lp & 0xffff) as i16 as i32;
    let y = ((lp >> 16) & 0xffff) as i16 as i32;
    match m {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hw, &mut ps);
            if a.open { paint(a, hdc); }
            EndPaint(hw, &ps);
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xffff) as u32 == HTCLIENT && a.open {
                let mut p: POINT = zeroed();
                GetCursorPos(&mut p);
                ScreenToClient(hw, &mut p);
                SetCursor(LoadCursorW(null_mut(), cursor_at(a, p.x, p.y)));
                1
            } else { DefWindowProcW(hw, m, wpm, lp) }
        }
        WM_LBUTTONDOWN => { down(a, x, y); 0 }
        WM_MOUSEMOVE => { mv(a, x, y); 0 }
        WM_LBUTTONUP => { up(a, x, y); 0 }
        WM_MOUSEWHEEL => {
            if a.phase == 1 {
                let d = (wpm >> 16) as u16 as i16;
                if d > 0 { a.wi = (a.wi + 1).min(2); } else { a.wi = a.wi.saturating_sub(1); }
                inval(a);
            }
            0
        }
        WM_RBUTTONDOWN => {
            if a.phase == 1 && a.mode != 1 && a.mode != 2 {
                a.phase = 0; a.typing = false; a.shapes.clear(); a.hist.clear(); a.fut.clear(); a.selsh = None;
                inval(a);
            } else { DestroyWindow(hw); }
            0
        }
        WM_CHAR => {
            if a.typing {
                let c = wpm as u16;
                if let Some(s) = a.shapes.last_mut() { if c == 8 { s.txt.pop(); } else if c >= 32 { s.txt.push(c); } }
                inval(a);
            }
            0
        }
        WM_KEYDOWN => {
            let k = wpm as u16;
            let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
            if k == VK_ESCAPE {
                if a.typing { a.typing = false; a.shapes.pop(); a.hist.pop(); inval(a); } else { DestroyWindow(hw); }
            } else if k == VK_RETURN {
                if (ctrl || !a.typing) && a.phase == 1 { finish(a, false); } else if a.typing { commit(a); }
            } else if k == VK_DELETE && !a.typing && a.phase == 1 {
                if let Some(i) = a.selsh { if i < a.shapes.len() { snap(a); a.shapes.remove(i); a.selsh = None; inval(a); } }
            } else if ctrl && k == 0x41 && !a.typing {
                a.sel = (0, 0, a.vw, a.vh); a.phase = 1; inval(a);
            } else if ctrl && !a.typing && a.phase == 1 {
                match k { 0x43 => finish(a, false), 0x53 => finish(a, true), 0x5A => act(a, 10), 0x59 => act(a, 11), _ => {} }
            } else if !ctrl && !a.typing && a.phase == 1 && (0x30..=0x39).contains(&k) {
                act(a, if k == 0x30 { 9 } else { (k - 0x31) as i32 });
            }
            0
        }
        WM_DESTROY => {
            free_dc(a.base); free_dc(a.dim); free_dc(a.back);
            if !a.font.is_null() { DeleteObject(a.font); }
            a.base = null_mut(); a.dim = null_mut(); a.back = null_mut(); a.font = null_mut();
            a.shapes.clear(); a.hist.clear(); a.fut.clear(); a.wins.clear();
            a.open = false;
            0
        }
        _ => DefWindowProcW(hw, m, wpm, lp),
    }
}

// ---------- main (tray) window ----------
unsafe fn menu() {
    let mh = CreatePopupMenu();
    let rec_on = rec().is_some();
    let items: [(u32, &str, u32); 12] = [
        (101, "Chụp vùng chữ nhật\tCtrl+Shift+Z", 0), (102, "Chụp toàn màn hình\tPrtSc", 0), (103, "Chụp cửa sổ hiện hành\tAlt+PrtSc", 0),
        (104, "Chụp cửa sổ / đối tượng\tShift+PrtSc", 0), (105, "Chụp vùng kích thước cố định\tCtrl+Alt+Shift+PrtSc", 0), (106, "Lặp lại lần chụp cuối", 0),
        (107, if rec_on { "Dừng quay màn hình\tCtrl+Alt+R" } else { "Quay vùng chọn\tCtrl+Alt+R" }, 0), (108, "Quay toàn màn hình", 0),
        (110, "Mở file cấu hình (framex.ini)", 0), (111, "Khởi động cùng Windows", if autorun(false) { MF_CHECKED } else { 0 }),
        (0, "", MF_SEPARATOR), (112, "Thoát", 0),
    ];
    for (id, s, f) in items { let t = w(s); AppendMenuW(mh, f, id as usize, t.as_ptr()); }
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(MAIN);
    TrackPopupMenu(mh, TPM_RIGHTBUTTON, pt.x, pt.y, 0, MAIN, null());
    PostMessageW(MAIN, WM_NULL, 0, 0);
    DestroyMenu(mh);
}
unsafe extern "system" fn mwp(hw: HWND, m: u32, wpm: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_HOTKEY => {
            match wpm { 1 => start_capture(1, false), 2 | 6 => start_capture(0, false), 3 => start_capture(2, false), 4 => start_capture(3, false), 5 => start_capture(4, false), 7 => start_capture(5, false), _ => {} }
            0
        }
        WM_TRAY => {
            if lp as u32 == WM_LBUTTONUP { start_capture(0, true); } else if lp as u32 == WM_RBUTTONUP { menu(); }
            0
        }
        WM_COMMAND => {
            match (wpm & 0xffff) as u32 {
                101 => start_capture(0, true), 102 => start_capture(1, true), 103 => start_capture(2, true), 104 => start_capture(3, true),
                105 => start_capture(4, true), 106 => start_capture(6, true), 107 => start_capture(5, true), 108 => start_capture(8, true),
                110 => { load_cfg(); ShellExecuteW(null_mut(), w("open").as_ptr(), w("notepad.exe").as_ptr(), w(&ini_path().display().to_string()).as_ptr(), null(), 1); }
                111 => { autorun(true); }
                112 => { stop_record(); Shell_NotifyIconW(NIM_DELETE, &nid()); PostQuitMessage(0); }
                _ => {}
            }
            0
        }
        WM_DONE => {
            let s = *Box::from_raw(lp as *mut String);
            balloon("FrameX", &format!("Đã lưu video: {}", s));
            0
        }
        _ => DefWindowProcW(hw, m, wpm, lp),
    }
}

fn main() {
    unsafe {
        let mtx = CreateMutexW(null(), 0, w("FrameX_Single").as_ptr());
        if mtx.is_null() || GetLastError() == ERROR_ALREADY_EXISTS { return; }
        SetProcessDPIAware();
        load_cfg();
        let hi = GetModuleHandleW(null());
        let c1 = w("FrameX");
        let c2 = w("FrameXMain");
        let wc = WNDCLASSW { lpfnWndProc: Some(wp), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_CROSS), lpszClassName: c1.as_ptr(), ..zeroed() };
        RegisterClassW(&wc);
        let wc2 = WNDCLASSW { lpfnWndProc: Some(mwp), hInstance: hi, lpszClassName: c2.as_ptr(), ..zeroed() };
        RegisterClassW(&wc2);
        MAIN = CreateWindowExW(0, c2.as_ptr(), c2.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), hi, null());
        let mut n = nid();
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = WM_TRAY;
        n.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        put(&mut n.szTip, "FrameX - Ctrl+Shift+Z để chụp");
        Shell_NotifyIconW(NIM_ADD, &n);
        let (alt, ctl, sh, nr) = (1u32, 2u32, 4u32, 0x4000u32);
        let hk: [(i32, u32, u32); 7] = [(1, nr, 0x2C), (2, ctl | nr, 0x2C), (3, alt | nr, 0x2C), (4, sh | nr, 0x2C), (5, ctl | alt | sh | nr, 0x2C), (6, ctl | sh | nr, 0x5A), (7, ctl | alt | nr, 0x52)];
        let mut failed = false;
        for (id, md, vk) in hk { if RegisterHotKey(MAIN, id, md, vk) == 0 { failed = true; } }
        if failed { balloon("FrameX", "Một số phím tắt đang bị app khác chiếm (vd. Snipping Tool giữ PrtSc). Dùng menu ở khay hệ thống."); }
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
