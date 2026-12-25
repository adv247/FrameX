use std::io::Write;

fn sd_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (pax, pay) = (px - ax, py - ay);
    let (bax, bay) = (bx - ax, by - ay);
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}
fn sd_rbox(px: f32, py: f32, c: f32, hw: f32, r: f32) -> f32 {
    let qx = (px - c).abs() - hw + r;
    let qy = (py - c).abs() - hw + r;
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

fn render(n: u32) -> Vec<u8> {
    let s = n as f32;
    let pw = 1.0 / s;
    let segs: [(f32, f32, f32, f32, f32); 10] = [
        (0.24, 0.24, 0.24, 0.38, 0.03), (0.24, 0.24, 0.38, 0.24, 0.03),
        (0.76, 0.24, 0.62, 0.24, 0.03), (0.76, 0.24, 0.76, 0.38, 0.03),
        (0.24, 0.76, 0.24, 0.62, 0.03), (0.24, 0.76, 0.38, 0.76, 0.03),
        (0.76, 0.76, 0.62, 0.76, 0.03), (0.76, 0.76, 0.76, 0.62, 0.03),
        (0.41, 0.41, 0.59, 0.59, 0.034), (0.59, 0.41, 0.41, 0.59, 0.034),
    ];
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            let d = sd_rbox(px, py, 0.5, 0.46, 0.2);
            let cover = (0.5 - d / pw).clamp(0.0, 1.0);
            let t = (px + py) / 2.0;
            let (br, bg, bb) = (lerp(10.0, 124.0, t), lerp(132.0, 58.0, t), lerp(255.0, 237.0, t));
            let mut df = f32::MAX;
            for &(ax, ay, bx, by, th) in segs.iter() { df = df.min(sd_seg(px, py, ax, ay, bx, by) - th); }
            let fg = (0.5 - df / pw).clamp(0.0, 1.0);
            out.push(lerp(br, 255.0, fg) as u8);
            out.push(lerp(bg, 255.0, fg) as u8);
            out.push(lerp(bb, 255.0, fg) as u8);
            out.push((cover * 255.0) as u8);
        }
    }
    out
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
fn png(n: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for y in 0..n as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * n as usize * 4..(y + 1) * n as usize * 4]);
    }
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9);
    let mut o = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut ih = Vec::new();
    ih.extend(n.to_be_bytes());
    ih.extend(n.to_be_bytes());
    ih.extend([8, 6, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &ih);
    chunk(&mut o, b"IDAT", &z);
    chunk(&mut o, b"IEND", &[]);
    o
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" { return; }
    let sizes = [16u32, 32, 48, 256];
    let pngs: Vec<Vec<u8>> = sizes.iter().map(|&n| png(n, &render(n))).collect();
    let mut ico: Vec<u8> = Vec::new();
    ico.extend([0u8, 0, 1, 0]);
    ico.extend((sizes.len() as u16).to_le_bytes());
    let mut off = 6 + 16 * sizes.len() as u32;
    for (i, &n) in sizes.iter().enumerate() {
        let b = if n >= 256 { 0u8 } else { n as u8 };
        ico.extend([b, b, 0, 0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((pngs[i].len() as u32).to_le_bytes());
        ico.extend(off.to_le_bytes());
        off += pngs[i].len() as u32;
    }
    for p in &pngs { ico.extend_from_slice(p); }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("framex.ico");
    std::fs::File::create(&out).unwrap().write_all(&ico).unwrap();
    let mut res = winresource::WindowsResource::new();
    res.set_icon(out.to_str().unwrap());
    res.set("ProductName", "FrameX");
    res.set("FileDescription", "FrameX - Chup man hinh");
    res.compile().unwrap();
}
