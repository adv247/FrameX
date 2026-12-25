use super::*;
use windows_sys::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OPENFILENAMEW};

pub(crate) fn stamp() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

pub(crate) unsafe fn copy_clip(hw: HWND, wd: i32, ht: i32, px: &[u8]) {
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

pub(crate) unsafe fn set_text(hw: HWND, s: &str) {
    let v = w(s);
    let g = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2);
    let p = GlobalLock(g) as *mut u16;
    copy_nonoverlapping(v.as_ptr(), p, v.len());
    GlobalUnlock(g);
    if OpenClipboard(hw) != 0 { EmptyClipboard(); SetClipboardData(13, g); CloseClipboard(); }
}

pub(crate) unsafe fn copy_file_clip(hw: HWND, path: &str) {
    let wp: Vec<u16> = path.encode_utf16().chain([0u16, 0u16]).collect();
    let n = 20 + wp.len() * 2;
    let g = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, n);
    let p = GlobalLock(g) as *mut u8;
    *(p as *mut u32) = 20;
    *(p.add(16) as *mut u32) = 1;
    copy_nonoverlapping(wp.as_ptr() as *const u8, p.add(20), wp.len() * 2);
    GlobalUnlock(g);
    if OpenClipboard(hw) != 0 { EmptyClipboard(); SetClipboardData(15, g); CloseClipboard(); }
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
pub(crate) fn png(wd: u32, ht: u32, px: &[u8]) -> Vec<u8> {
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
pub(crate) fn jpg(wd: u32, ht: u32, px: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((wd * ht * 3) as usize);
    for c in px.chunks_exact(4) { rgb.extend([c[2], c[1], c[0]]); }
    let mut out = Vec::new();
    {
        let enc = jpeg_encoder::Encoder::new(&mut out, 85);
        let _ = enc.encode(&rgb, wd as u16, ht as u16, jpeg_encoder::ColorType::Rgb);
    }
    out
}
pub(crate) fn write_image(path: &str, wd: i32, ht: i32, px: &[u8]) -> bool {
    let lower = path.to_lowercase();
    let data = if lower.ends_with(".jpg") || lower.ends_with(".jpeg") { jpg(wd as u32, ht as u32, px) } else { png(wd as u32, ht as u32, px) };
    if let Some(p) = std::path::Path::new(path).parent() { let _ = std::fs::create_dir_all(p); }
    std::fs::write(path, data).is_ok()
}

pub(crate) unsafe fn save_dialog(owner: HWND, dir: &str, name: &str) -> Option<String> {
    let mut file = [0u16; 520];
    for (i, c) in name.encode_utf16().take(500).enumerate() { file[i] = c; }
    let mut filt: Vec<u16> = Vec::new();
    for p in ["PNG (*.png)", "*.png", "JPEG (*.jpg)", "*.jpg"] { filt.extend(p.encode_utf16()); filt.push(0); }
    filt.push(0);
    let d = w(dir);
    let title = w("Lưu ảnh FrameX");
    let mut o: OPENFILENAMEW = zeroed();
    o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    o.hwndOwner = owner;
    o.lpstrFilter = filt.as_ptr();
    o.nFilterIndex = 1;
    o.lpstrFile = file.as_mut_ptr();
    o.nMaxFile = 520;
    o.lpstrInitialDir = d.as_ptr();
    o.lpstrTitle = title.as_ptr();
    o.Flags = 0x2 | 0x800 | 0x8;
    if GetSaveFileNameW(&mut o) == 0 { return None; }
    let n = file.iter().position(|&c| c == 0).unwrap_or(520);
    let mut p = String::from_utf16_lossy(&file[..n]);
    let l = p.to_lowercase();
    if !(l.ends_with(".png") || l.ends_with(".jpg") || l.ends_with(".jpeg")) { p.push_str(if o.nFilterIndex == 2 { ".jpg" } else { ".png" }); }
    Some(p)
}

pub(crate) fn recent_files() -> Vec<String> {
    let mut v: Vec<(std::time::SystemTime, String)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&cfg().save_dir) {
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
            if ext == "png" || ext == "jpg" || ext == "jpeg" {
                if let Ok(m) = e.metadata().and_then(|m| m.modified()) { v.push((m, p.display().to_string())); }
            }
        }
    }
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().take(10).map(|x| x.1).collect()
}

pub(crate) unsafe fn open_dir() {
    let d = cfg().save_dir.clone();
    let _ = std::fs::create_dir_all(&d);
    ShellExecuteW(null_mut(), w("open").as_ptr(), w(&d).as_ptr(), null(), null(), 1);
}
