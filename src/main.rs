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

// ---------- GDI+ flat API (own bindings) ----------
type P = *mut c_void;
#[repr(C)]
struct GsIn { ver: u32, cb: *const c_void, nobg: i32, noext: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct PF { x: f32, y: f32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct RF { x: f32, y: f32, w: f32, h: f32 }
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(tok: *mut usize, inp: *const GsIn, out: *mut c_void) -> i32;
    fn GdipCreateFromHDC(h: HDC, g: *mut P) -> i32;
    fn GdipDeleteGraphics(g: P) -> i32;
    fn GdipFlush(g: P, i: i32) -> i32;
    fn GdipSetSmoothingMode(g: P, m: i32) -> i32;
    fn GdipSetPixelOffsetMode(g: P, m: i32) -> i32;
    fn GdipSetTextRenderingHint(g: P, m: i32) -> i32;
    fn GdipSetClipRect(g: P, x: f32, y: f32, w: f32, h: f32, m: i32) -> i32;
    fn GdipResetClip(g: P) -> i32;
    fn GdipCreateSolidFill(c: u32, b: *mut P) -> i32;
    fn GdipDeleteBrush(b: P) -> i32;
    fn GdipCreatePen1(c: u32, w: f32, u: i32, p: *mut P) -> i32;
    fn GdipDeletePen(p: P) -> i32;
    fn GdipSetPenLineCap197819(p: P, s: i32, e: i32, d: i32) -> i32;
    fn GdipSetPenLineJoin(p: P, j: i32) -> i32;
    fn GdipSetPenDashStyle(p: P, s: i32) -> i32;
    fn GdipFillEllipse(g: P, b: P, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawEllipse(g: P, p: P, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillRectangle(g: P, b: P, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawRectangle(g: P, p: P, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawLine(g: P, p: P, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipDrawLines(g: P, p: P, pts: *const PF, n: i32) -> i32;
    fn GdipDrawCurve2(g: P, p: P, pts: *const PF, n: i32, t: f32) -> i32;
    fn GdipFillPolygon(g: P, b: P, pts: *const PF, n: i32, mode: i32) -> i32;
    fn GdipDrawPolygon(g: P, p: P, pts: *const PF, n: i32) -> i32;
    fn GdipDrawArc(g: P, p: P, x: f32, y: f32, w: f32, h: f32, s: f32, sw: f32) -> i32;
    fn GdipCreatePath(mode: i32, path: *mut P) -> i32;
    fn GdipDeletePath(path: P) -> i32;
    fn GdipAddPathArc(path: P, x: f32, y: f32, w: f32, h: f32, s: f32, sw: f32) -> i32;
    fn GdipClosePathFigure(path: P) -> i32;
    fn GdipFillPath(g: P, b: P, path: P) -> i32;
    fn GdipDrawPath(g: P, p: P, path: P) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, coll: P, fam: *mut P) -> i32;
    fn GdipDeleteFontFamily(fam: P) -> i32;
    fn GdipCreateFont(fam: P, size: f32, style: i32, unit: i32, font: *mut P) -> i32;
    fn GdipDeleteFont(font: P) -> i32;
    fn GdipCreateStringFormat(flags: i32, lang: u16, f: *mut P) -> i32;
    fn GdipDeleteStringFormat(f: P) -> i32;
    fn GdipSetStringFormatAlign(f: P, a: i32) -> i32;
    fn GdipSetStringFormatLineAlign(f: P, a: i32) -> i32;
    fn GdipSetStringFormatTrimming(f: P, t: i32) -> i32;
    fn GdipDrawString(g: P, s: *const u16, len: i32, font: P, rect: *const RF, fmt: P, brush: P) -> i32;
}

fn ca(c: u32, a: u8) -> u32 { (a as u32) << 24 | (c & 0xff) << 16 | ((c >> 8) & 0xff) << 8 | ((c >> 16) & 0xff) }
fn argb(r: u8, g: u8, b: u8, a: u8) -> u32 { (a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32 }
unsafe fn gnew(h: HDC) -> P {
    let mut g: P = null_mut();
    GdipCreateFromHDC(h, &mut g);
    GdipSetSmoothingMode(g, 4);
    GdipSetPixelOffsetMode(g, 4);
    GdipSetTextRenderingHint(g, 4);
    g
}
unsafe fn mkbrush(c: u32) -> P { let mut b: P = null_mut(); GdipCreateSolidFill(c, &mut b); b }
unsafe fn mkpen(c: u32, lw: f32) -> P {
    let mut p: P = null_mut();
    GdipCreatePen1(c, lw, 2, &mut p);
    GdipSetPenLineCap197819(p, 2, 2, 2);
    GdipSetPenLineJoin(p, 2);
    p
}
unsafe fn fell(g: P, x: f32, y: f32, wd: f32, ht: f32, c: u32) { let b = mkbrush(c); GdipFillEllipse(g, b, x, y, wd, ht); GdipDeleteBrush(b); }
unsafe fn dell(g: P, x: f32, y: f32, wd: f32, ht: f32, c: u32, lw: f32) { let p = mkpen(c, lw); GdipDrawEllipse(g, p, x, y, wd, ht); GdipDeletePen(p); }
unsafe fn ln(g: P, x1: f32, y1: f32, x2: f32, y2: f32, c: u32, lw: f32) { let p = mkpen(c, lw); GdipDrawLine(g, p, x1, y1, x2, y2); GdipDeletePen(p); }
unsafe fn fpoly(g: P, pts: &[PF], c: u32) { let b = mkbrush(c); GdipFillPolygon(g, b, pts.as_ptr(), pts.len() as i32, 0); GdipDeleteBrush(b); }
unsafe fn dpoly(g: P, pts: &[PF], c: u32, lw: f32) { let p = mkpen(c, lw); GdipDrawPolygon(g, p, pts.as_ptr(), pts.len() as i32); GdipDeletePen(p); }
unsafe fn dlines(g: P, pts: &[PF], c: u32, lw: f32) { let p = mkpen(c, lw); GdipDrawLines(g, p, pts.as_ptr(), pts.len() as i32); GdipDeletePen(p); }
unsafe fn rrpath(x: f32, y: f32, wd: f32, ht: f32, r: f32) -> P {
    let mut p: P = null_mut();
    let r = r.min(wd / 2.0).min(ht / 2.0).max(0.1);
    let d = r * 2.0;
    GdipCreatePath(0, &mut p);
    GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(p, x + wd - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(p, x + wd - d, y + ht - d, d, d, 0.0, 90.0);
    GdipAddPathArc(p, x, y + ht - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}
unsafe fn frr(g: P, x: f32, y: f32, wd: f32, ht: f32, r: f32, c: u32) { let p = rrpath(x, y, wd, ht, r); let b = mkbrush(c); GdipFillPath(g, b, p); GdipDeleteBrush(b); GdipDeletePath(p); }
unsafe fn drr(g: P, x: f32, y: f32, wd: f32, ht: f32, r: f32, c: u32, lw: f32) { let p = rrpath(x, y, wd, ht, r); let pen = mkpen(c, lw); GdipDrawPath(g, pen, p); GdipDeletePen(pen); GdipDeletePath(p); }
unsafe fn shadow(g: P, x: f32, y: f32, wd: f32, ht: f32, r: f32) {
    for k in (1..=7).rev() {
        let e = k as f32 * 1.6;
        frr(g, x - e, y - e + 4.0, wd + e * 2.0, ht + e * 2.0, r + e, argb(0, 0, 0, 9));
    }
}
fn u16s(s: &str) -> Vec<u16> { s.encode_utf16().collect() }
unsafe fn txt(g: P, s: &str, x: f32, y: f32, wd: f32, ht: f32, size: f32, bold: bool, c: u32, ha: i32, vc: bool) {
    let v = u16s(s);
    let mut fam: P = null_mut();
    GdipCreateFontFamilyFromName(w("Segoe UI").as_ptr(), null_mut(), &mut fam);
    if fam.is_null() { return; }
    let mut font: P = null_mut();
    GdipCreateFont(fam, size, if bold { 1 } else { 0 }, 2, &mut font);
    let mut f: P = null_mut();
    GdipCreateStringFormat(0x1000, 0, &mut f);
    GdipSetStringFormatAlign(f, ha);
    GdipSetStringFormatLineAlign(f, if vc { 1 } else { 0 });
    GdipSetStringFormatTrimming(f, 3);
    let b = mkbrush(c);
    let rc = RF { x, y, w: wd, h: ht };
    GdipDrawString(g, v.as_ptr(), v.len() as i32, font, &rc, f, b);
    GdipDeleteBrush(b);
    GdipDeleteStringFormat(f);
    GdipDeleteFont(font);
    GdipDeleteFontFamily(fam);
}

// ---------- constants / state ----------
const BTN: i32 = 36;
const PAD: i32 = 10;
const TW: i32 = 668;
const TH: i32 = 96;
const BMP_OBJ: u32 = 7;
const WID: [i32; 3] = [2, 4, 6];
const fn rgb(r: u8, g: u8, b: u8) -> u32 { r as u32 | (g as u32) << 8 | (b as u32) << 16 }
const COLS: [u32; 7] = [rgb(229, 57, 53), rgb(255, 152, 0), rgb(255, 214, 0), rgb(67, 160, 71), rgb(30, 136, 229), rgb(20, 20, 20), rgb(255, 255, 255)];
const COLN: [&str; 7] = ["Đỏ", "Cam", "Vàng", "Xanh lá", "Xanh dương", "Đen", "Trắng"];
const THN: [&str; 3] = ["Nét mảnh", "Nét vừa", "Nét dày"];
const STAT: [&str; 16] = [
    "Chọn / dời hình  •  1  •  Del: xoá", "Bút vẽ tay  •  2", "Đường thẳng  •  3  •  Shift: góc 45°", "Mũi tên  •  4  •  Shift: góc 45°",
    "Khung  •  5  •  Shift: hình vuông", "Elip  •  6  •  Shift: hình tròn", "Dạ quang  •  7", "Chữ  •  8  •  bấm để gõ, Enter xong",
    "Đánh số tự động  •  9", "Làm mờ  •  0  •  che thông tin nhạy cảm", "Hoàn tác  •  Ctrl+Z", "Làm lại  •  Ctrl+Y",
    "Chép ảnh  •  Enter / Ctrl+C", "Lưu PNG  •  Ctrl+S", "Chia sẻ: Zalo, Telegram, Messenger…", "Đóng  •  Esc",
];
const ACC: u32 = 0xFF0A84FF;
const WM_TRAY: u32 = WM_APP + 1;
const WM_DONE: u32 = WM_APP + 2;
type R4 = (i32, i32, i32, i32);

// Tool ids: 0 select, 1 pen, 2 line, 3 arrow, 4 rect, 5 ellipse, 6 highlight, 7 text, 8 number, 9 blur
#[derive(Clone)]
struct Shape { t: u8, c: u32, w: i32, x1: i32, y1: i32, x2: i32, y2: i32, pts: Vec<(i32, i32)>, txt: Vec<u16>, n: i32 }

struct App {
    hw: HWND, base: HDC, dim: HDC, back: HDC,
    vx: i32, vy: i32, vw: i32, vh: i32,
    open: bool, mode: u8, phase: u8, drag: bool, drawing: bool, typing: bool, moving: bool,
    sx: i32, sy: i32, cx: i32, cy: i32, mx: i32, my: i32, hd: i32, hv: i32,
    sel: R4, hov: R4, last: R4,
    tool: u8, col: usize, wi: usize, selsh: Option<usize>,
    shapes: Vec<Shape>, hist: Vec<Vec<Shape>>, fut: Vec<Vec<Shape>>, wins: Vec<R4>,
}
static mut A: App = App {
    hw: null_mut(), base: null_mut(), dim: null_mut(), back: null_mut(),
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
static mut FW: (Vec<String>, usize) = (Vec::new(), 0);
fn fw() -> &'static mut (Vec<String>, usize) { unsafe { &mut *std::ptr::addr_of_mut!(FW) } }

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
unsafe fn alpha(h: HDC, l: i32, t: i32, r: i32, b: i32, c: u32, a: u8) {
    if r <= l || b <= t { return; }
    let m = mem_dc(h, 1, 1);
    SetPixel(m, 0, 0, c);
    let bf = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: a, AlphaFormat: 0 };
    AlphaBlend(h, l, t, r - l, b - t, m, 0, 0, 1, 1, bf);
    free_dc(m);
}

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

// ---------- annotation drawing (anti-aliased) ----------
unsafe fn draw(g: P, h: HDC, s: &Shape, ox: i32, oy: i32, base: HDC, caret: bool) {
    let (x1, y1, x2, y2) = ((s.x1 + ox) as f32, (s.y1 + oy) as f32, (s.x2 + ox) as f32, (s.y2 + oy) as f32);
    let (l, t) = (x1.min(x2), y1.min(y2));
    let (wd, ht) = ((x2 - x1).abs(), (y2 - y1).abs());
    let col = ca(s.c, 255);
    let lw = s.w as f32;
    match s.t {
        1 => {
            let p: Vec<PF> = s.pts.iter().map(|&(x, y)| PF { x: (x + ox) as f32, y: (y + oy) as f32 }).collect();
            if p.len() >= 3 {
                let pen = mkpen(col, lw);
                GdipDrawCurve2(g, pen, p.as_ptr(), p.len() as i32, 0.4);
                GdipDeletePen(pen);
            } else if p.len() == 2 { dlines(g, &p, col, lw); }
            else if p.len() == 1 { fell(g, p[0].x - lw / 2.0, p[0].y - lw / 2.0, lw, lw, col); }
        }
        2 => ln(g, x1, y1, x2, y2, col, lw),
        3 => {
            let a = (y2 - y1).atan2(x2 - x1);
            let hl = 10.0 + 3.0 * lw;
            let (bx, by) = (x2 - a.cos() * hl * 0.7, y2 - a.sin() * hl * 0.7);
            ln(g, x1, y1, bx, by, col, lw);
            let p = [
                PF { x: x2, y: y2 },
                PF { x: x2 - hl * (a - 0.45).cos(), y: y2 - hl * (a - 0.45).sin() },
                PF { x: x2 - hl * (a + 0.45).cos(), y: y2 - hl * (a + 0.45).sin() },
            ];
            fpoly(g, &p, col);
            dpoly(g, &p, col, 1.0);
        }
        4 => { let pen = mkpen(col, lw); GdipDrawRectangle(g, pen, l, t, wd, ht); GdipDeletePen(pen); }
        5 => dell(g, l, t, wd, ht, col, lw),
        6 => { let b = mkbrush(ca(s.c, 110)); GdipFillRectangle(g, b, l, t, wd, ht); GdipDeleteBrush(b); }
        7 => {
            let mut v = String::from_utf16_lossy(&s.txt);
            if caret { v.push('|'); }
            txt(g, &v, x1, y1, 4000.0, 400.0, (10 + 3 * s.w) as f32, true, col, 0, false);
        }
        8 => {
            let rad = (10 + 2 * s.w) as f32;
            fell(g, x1 - rad, y1 - rad, rad * 2.0, rad * 2.0, col);
            dell(g, x1 - rad, y1 - rad, rad * 2.0, rad * 2.0, argb(255, 255, 255, 235), 1.6);
            let tc = if s.c == COLS[6] || s.c == COLS[2] { argb(0, 0, 0, 255) } else { argb(255, 255, 255, 255) };
            txt(g, &s.n.to_string(), x1 - rad, y1 - rad, rad * 2.0, rad * 2.0, rad * 1.15, true, tc, 1, true);
        }
        _ => {
            GdipFlush(g, 1);
            let (l, t, r, b) = (l as i32, t as i32, (l + wd) as i32, (t + ht) as i32);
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

// ---------- geometry ----------
fn cur_sel(a: &App) -> R4 {
    if a.phase > 0 { return a.sel; }
    if a.mode == 3 || a.mode == 4 { return a.hov; }
    if a.drag { return (a.sx.min(a.cx), a.sy.min(a.cy), a.sx.max(a.cx), a.sy.max(a.cy)); }
    (0, 0, 0, 0)
}
fn tb_pos(a: &App) -> (i32, i32) {
    let (_, t, r, b) = a.sel;
    let tx = (r - TW).max(0).min((a.vw - TW).max(0));
    let mut ty = b + 12;
    if ty + TH > a.vh { ty = t - TH - 12; }
    if ty < 0 { ty = b - TH - 12; }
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
    handles(a.sel).iter().position(|&(hx, hy)| (x - hx).abs() <= 8 && (y - hy).abs() <= 8).map(|i| i as i32)
}
unsafe fn inval(a: &App) { InvalidateRect(a.hw, null(), 0); }

struct It { k: u8, id: i32, x: i32, y: i32, w: i32, h: i32 }
fn items() -> (Vec<It>, Vec<i32>, Vec<i32>, i32) {
    let mut v = Vec::new();
    let (mut s1, mut s2) = (Vec::new(), Vec::new());
    let mut x = PAD;
    let y = PAD;
    for i in 0..10 { v.push(It { k: 0, id: i, x, y, w: BTN, h: BTN }); x += BTN + 2; }
    x += 5; s1.push(x); x += 6;
    for i in 10..12 { v.push(It { k: 0, id: i, x, y, w: BTN, h: BTN }); x += BTN + 2; }
    x += 5; s1.push(x); x += 6;
    for i in 12..15 { v.push(It { k: 0, id: i, x, y, w: BTN, h: BTN }); x += BTN + 2; }
    x += 5; s1.push(x); x += 6;
    v.push(It { k: 0, id: 15, x, y, w: BTN, h: BTN });
    let y2 = PAD + BTN + 10;
    let mut x = PAD + 2;
    for i in 0..7 { v.push(It { k: 1, id: i, x, y: y2, w: 28, h: 30 }); x += 28; }
    x += 6; s2.push(x); x += 8;
    for i in 0..3 { v.push(It { k: 2, id: i, x, y: y2, w: 34, h: 30 }); x += 34; }
    x += 6; s2.push(x); x += 12;
    (v, s1, s2, x)
}
fn tb_hit(a: &App, x: i32, y: i32) -> i32 {
    let (tx, ty) = tb_pos(a);
    let (lx, ly) = (x - tx, y - ty);
    items().0.iter().position(|it| lx >= it.x && lx < it.x + it.w && ly >= it.y && ly < it.y + it.h).map(|i| i as i32).unwrap_or(-1)
}

// ---------- vector icons (24-unit grid) ----------
unsafe fn icon(g: P, id: i32, x: f32, y: f32, s: f32, c: u32, bg: u32) {
    let u = s / 24.0;
    let lw = 2.0 * u;
    let mir = id == 11;
    let px = |v: f32| if mir { x + (24.0 - v) * u } else { x + v * u };
    let py = |v: f32| y + v * u;
    let pt = |a: f32, b: f32| PF { x: px(a), y: py(b) };
    match id {
        0 => {
            let p = [pt(6., 3.), pt(6., 19.), pt(10.5, 15.), pt(13.5, 21.), pt(16., 19.8), pt(13., 14.), pt(19., 14.)];
            fpoly(g, &p, c);
            dpoly(g, &p, c, 1.2 * u);
        }
        1 => {
            dpoly(g, &[pt(4., 20.), pt(5.2, 15.2), pt(16., 4.4), pt(19.6, 8.), pt(8.8, 18.8)], c, lw);
            ln(g, px(13.4), py(7.), px(17.), py(10.6), c, lw);
        }
        2 => {
            ln(g, px(5.), py(19.), px(19.), py(5.), c, lw);
            fell(g, px(3.), py(17.), 4. * u, 4. * u, c);
            fell(g, px(17.), py(3.), 4. * u, 4. * u, c);
        }
        3 => {
            ln(g, px(5.), py(19.), px(18.), py(6.), c, lw);
            dlines(g, &[pt(10., 6.), pt(18., 6.), pt(18., 14.)], c, lw);
        }
        4 => drr(g, px(4.), py(6.), 16. * u, 12. * u, 2. * u, c, lw),
        5 => dell(g, px(4.), py(5.), 16. * u, 14. * u, c, lw),
        6 => {
            dpoly(g, &[pt(5., 19.5), pt(5., 16.), pt(15.5, 5.5), pt(19., 9.), pt(8.5, 19.5)], c, lw);
            frr(g, px(4.), py(21.), 16. * u, 2.4 * u, 1.2 * u, (c & 0x00FFFFFF) | 0x8C000000);
        }
        7 => {
            ln(g, px(6.), py(6.5), px(18.), py(6.5), c, lw);
            ln(g, px(12.), py(6.5), px(12.), py(19.), c, lw);
            ln(g, px(9.), py(19.), px(15.), py(19.), c, lw);
        }
        8 => {
            dell(g, px(3.5), py(3.5), 17. * u, 17. * u, c, lw);
            txt(g, "1", px(3.5), py(3.5), 17. * u, 17. * u, 11. * u, true, c, 1, true);
        }
        9 => {
            for r in 0..3 { for q in 0..3 {
                let a = if (r + q) % 2 == 0 { 255 } else { 110 };
                frr(g, px(4. + q as f32 * 6.), py(4. + r as f32 * 6.), 4. * u, 4. * u, 1. * u, (c & 0x00FFFFFF) | (a << 24));
            } }
        }
        10 | 11 => {
            let pen = mkpen(c, lw);
            let sweep = if mir { -180.0 } else { 180.0 };
            GdipDrawArc(g, pen, x + 6. * u, y + 8.5 * u, 12. * u, 11. * u, 270.0, sweep);
            GdipDeletePen(pen);
            ln(g, px(12.), py(8.5), px(6.5), py(8.5), c, lw);
            ln(g, px(12.), py(19.5), px(8.), py(19.5), c, lw);
            dlines(g, &[pt(9.5, 5.5), pt(6.5, 8.5), pt(9.5, 11.5)], c, lw);
        }
        12 => {
            drr(g, px(8.5), py(3.5), 11.5 * u, 12.5 * u, 2.2 * u, c, lw);
            frr(g, px(3.5), py(8.), 12. * u, 12.5 * u, 2.2 * u, bg);
            drr(g, px(3.5), py(8.), 12. * u, 12.5 * u, 2.2 * u, c, lw);
        }
        13 => {
            drr(g, px(4.), py(4.), 16. * u, 16. * u, 2.5 * u, c, lw);
            dlines(g, &[pt(8., 4.), pt(8., 9.), pt(16., 9.), pt(16., 4.)], c, lw);
            drr(g, px(7.5), py(13.5), 9. * u, 6.5 * u, 1. * u, c, lw);
        }
        14 => {
            ln(g, px(6.), py(12.), px(18.), py(5.5), c, lw);
            ln(g, px(6.), py(12.), px(18.), py(18.5), c, lw);
            for &(a, b) in &[(6., 12.), (18., 5.5), (18., 18.5)] {
                fell(g, px(a) - 2.8 * u, py(b) - 2.8 * u, 5.6 * u, 5.6 * u, c);
            }
        }
        _ => {
            ln(g, px(6.), py(6.), px(18.), py(18.), c, lw);
            ln(g, px(18.), py(6.), px(6.), py(18.), c, lw);
        }
    }
}

fn status_text(a: &App) -> String {
    if a.hv >= 0 {
        if let Some(it) = items().0.get(a.hv as usize) {
            return match it.k {
                0 => STAT[it.id as usize].to_string(),
                1 => format!("Màu: {}", COLN[it.id as usize]),
                _ => format!("{}  •  lăn chuột để đổi", THN[it.id as usize]),
            };
        }
    }
    format!("{}  •  {}", STAT[a.tool as usize], THN[a.wi])
}

unsafe fn toolbar(a: &App, g: P) {
    let (tx, ty) = tb_pos(a);
    let (tx, ty) = (tx as f32, ty as f32);
    let (twf, thf) = (TW as f32, TH as f32);
    shadow(g, tx, ty, twf, thf, 14.0);
    frr(g, tx, ty, twf, thf, 14.0, argb(30, 30, 34, 248));
    drr(g, tx + 0.5, ty + 0.5, twf - 1.0, thf - 1.0, 14.0, argb(255, 255, 255, 28), 1.0);
    let (its, s1, s2, sx) = items();
    for sp in &s1 { ln(g, tx + *sp as f32, ty + PAD as f32 + 7.0, tx + *sp as f32, ty + (PAD + BTN) as f32 - 7.0, argb(255, 255, 255, 40), 1.0); }
    let y2 = (PAD + BTN + 10) as f32;
    for sp in &s2 { ln(g, tx + *sp as f32, ty + y2 + 6.0, tx + *sp as f32, ty + y2 + 24.0, argb(255, 255, 255, 40), 1.0); }
    for (i, it) in its.iter().enumerate() {
        let hovered = i as i32 == a.hv;
        let (ix, iy, iw, ih) = (tx + it.x as f32, ty + it.y as f32, it.w as f32, it.h as f32);
        match it.k {
            0 => {
                let active = it.id < 10 && it.id == a.tool as i32;
                let off = (it.id == 10 && a.hist.is_empty()) || (it.id == 11 && a.fut.is_empty());
                let mut bg = argb(30, 30, 34, 255);
                if active { frr(g, ix, iy, iw, ih, 9.0, ACC); bg = ACC; }
                else if hovered && !off { frr(g, ix, iy, iw, ih, 9.0, argb(255, 255, 255, 32)); bg = argb(62, 62, 66, 255); }
                let c = if active { argb(255, 255, 255, 255) } else if off { argb(200, 200, 208, 80) } else if it.id == 15 && hovered { argb(255, 110, 110, 255) } else { argb(228, 228, 234, 255) };
                icon(g, it.id, ix + (iw - 20.0) / 2.0, iy + (ih - 20.0) / 2.0, 20.0, c, bg);
            }
            1 => {
                let (cx, cy) = (ix + iw / 2.0, iy + ih / 2.0);
                if hovered { fell(g, cx - 12.0, cy - 12.0, 24.0, 24.0, argb(255, 255, 255, 30)); }
                fell(g, cx - 9.0, cy - 9.0, 18.0, 18.0, ca(COLS[it.id as usize], 255));
                dell(g, cx - 9.0, cy - 9.0, 18.0, 18.0, argb(255, 255, 255, 70), 1.0);
                if it.id as usize == a.col { dell(g, cx - 12.5, cy - 12.5, 25.0, 25.0, ACC, 2.2); }
            }
            _ => {
                let on = it.id as usize == a.wi;
                if on { frr(g, ix + 2.0, iy + 1.0, iw - 4.0, ih - 2.0, 8.0, ACC); }
                else if hovered { frr(g, ix + 2.0, iy + 1.0, iw - 4.0, ih - 2.0, 8.0, argb(255, 255, 255, 30)); }
                let d = 5.0 + it.id as f32 * 3.0;
                fell(g, ix + iw / 2.0 - d / 2.0, iy + ih / 2.0 - d / 2.0, d, d, argb(245, 245, 248, 255));
            }
        }
    }
    txt(g, &status_text(a), tx + sx as f32, ty + y2, twf - sx as f32 - PAD as f32, 30.0, 12.5, false, argb(170, 170, 180, 255), 0, true);
}

unsafe fn pill(g: P, x: f32, y: f32, text: &str, wd: f32) {
    shadow(g, x, y, wd, 26.0, 13.0);
    frr(g, x, y, wd, 26.0, 13.0, argb(30, 30, 34, 245));
    txt(g, text, x, y, wd, 26.0, 12.5, true, argb(240, 240, 245, 255), 1, true);
}

unsafe fn paint(a: &mut App, hdc: HDC) {
    let (vw, vh) = (a.vw, a.vh);
    BitBlt(a.back, 0, 0, vw, vh, a.dim, 0, 0, SRCCOPY);
    let (l, t, r, b) = cur_sel(a);
    let has = r > l && b > t;
    if has { BitBlt(a.back, l, t, r - l, b - t, a.base, l, t, SRCCOPY); }
    let g = gnew(a.back);
    if a.phase == 0 && !a.drag {
        let m = match a.mode { 3 => "Rê chuột chọn cửa sổ, bấm để chụp  •  Esc: thoát", 4 => "Bấm để đặt vùng cố định  •  Esc: thoát", 5 => "Kéo chọn vùng cần QUAY  •  Esc: thoát", _ => "Kéo chuột để chọn vùng chụp  •  Esc: thoát" };
        let wd = m.chars().count() as f32 * 7.4 + 40.0;
        pill(g, (vw as f32 - wd) / 2.0, 24.0, m, wd);
    }
    if has {
        SaveDC(a.back);
        IntersectClipRect(a.back, l, t, r, b);
        GdipSetClipRect(g, l as f32, t as f32, (r - l) as f32, (b - t) as f32, 0);
        let n = a.shapes.len();
        for (i, s) in a.shapes.iter().enumerate() { draw(g, a.back, s, 0, 0, a.base, a.typing && i + 1 == n); }
        if a.tool == 0 {
            if let Some(s) = a.selsh.and_then(|i| a.shapes.get(i)) {
                let (bl, bt, br, bb) = bbox(s);
                let pen = mkpen(ACC, 1.5);
                GdipSetPenDashStyle(pen, 1);
                GdipDrawRectangle(g, pen, bl as f32, bt as f32, (br - bl) as f32, (bb - bt) as f32);
                GdipDeletePen(pen);
            }
        }
        GdipResetClip(g);
        RestoreDC(a.back, -1);
        let pen = mkpen(ACC, 2.0);
        GdipDrawRectangle(g, pen, l as f32 - 1.0, t as f32 - 1.0, (r - l) as f32 + 2.0, (b - t) as f32 + 2.0);
        GdipDeletePen(pen);
        if a.phase == 1 {
            for (hx, hy) in handles(a.sel) {
                let (hx, hy) = (hx as f32, hy as f32);
                fell(g, hx - 7.0, hy - 6.0, 14.0, 14.0, argb(0, 0, 0, 40));
                fell(g, hx - 6.0, hy - 6.0, 12.0, 12.0, argb(255, 255, 255, 255));
                dell(g, hx - 6.0, hy - 6.0, 12.0, 12.0, ACC, 2.0);
            }
        }
        let s = format!("{} × {}", r - l, b - t);
        let wd = s.chars().count() as f32 * 7.6 + 24.0;
        let ly = if t > 40 { t as f32 - 36.0 } else { t as f32 + 10.0 };
        pill(g, l as f32, ly, &s, wd);
    }
    if a.phase == 1 { toolbar(a, g); }
    GdipDeleteGraphics(g);
    BitBlt(hdc, 0, 0, vw, vh, a.back, 0, 0, SRCCOPY);
}

// ---------- output ----------
unsafe fn render(a: &App) -> (i32, i32, Vec<u8>) {
    let (l, t, r, b) = a.sel;
    let (wd, ht) = (r - l, b - t);
    let d = mem_dc(a.base, wd, ht);
    BitBlt(d, 0, 0, wd, ht, a.base, l, t, SRCCOPY);
    let g = gnew(d);
    for s in &a.shapes { draw(g, d, s, -l, -t, a.base, false); }
    GdipFlush(g, 1);
    GdipDeleteGraphics(g);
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
unsafe fn note(msg: String) { PostMessageW(MAIN, WM_DONE, 3, Box::into_raw(Box::new(msg)) as isize); }

// ---------- share to chat apps ----------
unsafe extern "system" fn fw_cb(h: HWND, _: LPARAM) -> BOOL {
    if IsWindowVisible(h) != 0 {
        let mut b = [0u16; 256];
        let n = GetWindowTextW(h, b.as_mut_ptr(), 256);
        if n > 0 {
            let t = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
            if !t.contains("framex") {
                let f = fw();
                if f.1 == 0 && f.0.iter().any(|k| t.contains(k.as_str())) { f.1 = h as usize; return 0; }
            }
        }
    }
    1
}
unsafe fn find_win(kws: &[&str]) -> HWND {
    let f = fw();
    f.0 = kws.iter().map(|s| s.to_string()).collect();
    f.1 = 0;
    EnumWindows(Some(fw_cb), 0);
    f.1 as HWND
}
unsafe fn key(vk: u16, up: bool) {
    let mut i: INPUT = zeroed();
    i.r#type = INPUT_KEYBOARD;
    i.Anonymous.ki = KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 };
    SendInput(1, &i, size_of::<INPUT>() as i32);
}
unsafe fn open_url(u: &str) { ShellExecuteW(null_mut(), w("open").as_ptr(), w(u).as_ptr(), null(), null(), 1); }
unsafe fn share(which: u8) {
    let (name, kws): (&str, &[&str]) = match which {
        0 => ("Zalo", &["zalo"]),
        1 => ("Telegram", &["telegram"]),
        2 => ("Messenger", &["messenger", "facebook"]),
        _ => ("Facebook", &["facebook", "messenger"]),
    };
    let mut h = find_win(kws);
    let mut launched = false;
    let mut web = false;
    if h.is_null() {
        launched = true;
        match which {
            0 => {
                let p = std::env::var("LOCALAPPDATA").unwrap_or_default() + "\\Programs\\Zalo\\Zalo.exe";
                if std::path::Path::new(&p).exists() { open_url(&p); } else { open_url("https://chat.zalo.me/"); web = true; }
            }
            1 => {
                let r = ShellExecuteW(null_mut(), w("open").as_ptr(), w("tg://").as_ptr(), null(), null(), 1);
                if (r as isize) <= 32 { open_url("https://web.telegram.org/"); web = true; }
            }
            2 => { open_url("https://www.facebook.com/messages/"); web = true; }
            _ => { open_url("https://www.facebook.com/"); web = true; }
        }
        for _ in 0..30 { Sleep(300); h = find_win(kws); if !h.is_null() { break; } }
        Sleep(1500);
    }
    if h.is_null() || (launched && web) {
        note(format!("Đã chép ảnh. Mở khung chat {} rồi nhấn Ctrl+V để dán.", name));
        return;
    }
    key(0x12, false); key(0x12, true);
    if IsIconic(h) != 0 { ShowWindow(h, SW_RESTORE); }
    SetForegroundWindow(h);
    Sleep(600);
    key(VK_CONTROL, false); key(0x56, false); key(0x56, true); key(VK_CONTROL, true);
    note(format!("Đã dán ảnh vào {}. Nhấn Enter để gửi.", name));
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
            free_dc(a.base); free_dc(a.dim); free_dc(a.back);
            a.base = null_mut(); a.dim = null_mut(); a.back = null_mut();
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
unsafe fn finish(a: &mut App, save: bool, share_to: i32) {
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
    if share_to >= 0 { let t = share_to as u8; std::thread::spawn(move || unsafe { share(t) }); }
}
unsafe fn share_menu(a: &mut App) {
    commit(a);
    let mh = CreatePopupMenu();
    let items: [(usize, &str, u32); 6] = [
        (201, "Gửi vào Zalo", 0), (202, "Gửi vào Telegram", 0), (203, "Gửi vào Messenger", 0), (204, "Gửi vào Facebook", 0),
        (0, "", MF_SEPARATOR), (205, "Chỉ chép ảnh vào clipboard", 0),
    ];
    for (id, s, f) in items { let t = w(s); AppendMenuW(mh, f, id, t.as_ptr()); }
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let cmd = TrackPopupMenu(mh, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, a.hw, null());
    DestroyMenu(mh);
    if cmd >= 201 && cmd <= 204 { finish(a, false, cmd - 201); }
    else if cmd == 205 { finish(a, false, -1); }
}
unsafe fn act(a: &mut App, i: i32) {
    commit(a);
    match i {
        0..=9 => { a.tool = i as u8; if i != 0 { a.selsh = None; } }
        10 => { if let Some(h) = a.hist.pop() { a.fut.push(std::mem::replace(&mut a.shapes, h)); a.selsh = None; } }
        11 => { if let Some(h) = a.fut.pop() { a.hist.push(std::mem::replace(&mut a.shapes, h)); a.selsh = None; } }
        12 => return finish(a, false, -1),
        13 => return finish(a, true, -1),
        14 => { share_menu(a); return; }
        _ => { DestroyWindow(a.hw); return; }
    }
    inval(a);
}
unsafe fn tb_click(a: &mut App, x: i32, y: i32) {
    let i = tb_hit(a, x, y);
    if i < 0 { return; }
    let (k, id) = { let its = items().0; (its[i as usize].k, its[i as usize].id) };
    match k {
        0 => { act(a, id); return; }
        1 => a.col = id as usize,
        _ => a.wi = id as usize,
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
            if s.t == 1 && s.pts.last() != Some(&(x, y)) { s.pts.push((x, y)); }
        }
        inval(a);
    } else if a.phase == 1 {
        let hv = if in_tb(a, x, y) { tb_hit(a, x, y) } else { -1 };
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
    if in_tb(a, x, y) { return if tb_hit(a, x, y) >= 0 { IDC_HAND } else { IDC_ARROW }; }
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
                if (ctrl || !a.typing) && a.phase == 1 { finish(a, false, -1); } else if a.typing { commit(a); }
            } else if k == VK_DELETE && !a.typing && a.phase == 1 {
                if let Some(i) = a.selsh { if i < a.shapes.len() { snap(a); a.shapes.remove(i); a.selsh = None; inval(a); } }
            } else if ctrl && k == 0x41 && !a.typing {
                a.sel = (0, 0, a.vw, a.vh); a.phase = 1; inval(a);
            } else if ctrl && !a.typing && a.phase == 1 {
                match k { 0x43 => finish(a, false, -1), 0x53 => finish(a, true, -1), 0x5A => act(a, 10), 0x59 => act(a, 11), _ => {} }
            } else if !ctrl && !a.typing && a.phase == 1 && (0x30..=0x39).contains(&k) {
                act(a, if k == 0x30 { 9 } else { (k - 0x31) as i32 });
            }
            0
        }
        WM_DESTROY => {
            free_dc(a.base); free_dc(a.dim); free_dc(a.back);
            a.base = null_mut(); a.dim = null_mut(); a.back = null_mut();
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
            if wpm == 2 { balloon("FrameX", &format!("Đã lưu video: {}", s)); } else { balloon("FrameX", &s); }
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
        let mut tok: usize = 0;
        let gi = GsIn { ver: 1, cb: null(), nobg: 0, noext: 0 };
        GdiplusStartup(&mut tok, &gi, null_mut());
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
        let mut ic = LoadIconW(hi, 1usize as PCWSTR);
        if ic.is_null() { ic = LoadIconW(null_mut(), IDI_APPLICATION); }
        n.hIcon = ic;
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
