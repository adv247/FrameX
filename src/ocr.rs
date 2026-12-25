use windows::core::HSTRING;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

pub(crate) fn recognize(px: &[u8], w: i32, h: i32) -> Result<String, String> {
    if w > 9000 || h > 9000 { return Err("Ảnh quá lớn để OCR (tối đa 9000 px mỗi chiều)".into()); }
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    run(px, w, h).map_err(|e| e.to_string())
}

fn run(px: &[u8], w: i32, h: i32) -> windows::core::Result<String> {
    let mut data = px.to_vec();
    let mut i = 3;
    while i < data.len() { data[i] = 255; i += 4; }
    let dw = DataWriter::new()?;
    dw.WriteBytes(&data)?;
    let buf = dw.DetachBuffer()?;
    let bmp = SoftwareBitmap::CreateCopyFromBuffer(&buf, BitmapPixelFormat::Bgra8, w, h)?;
    let vi = match Language::CreateLanguage(&HSTRING::from("vi")) {
        Ok(l) => OcrEngine::TryCreateFromLanguage(&l).ok(),
        Err(_) => None,
    };
    let eng = match vi {
        Some(e) => e,
        None => OcrEngine::TryCreateFromUserProfileLanguages()?,
    };
    let r = eng.RecognizeAsync(&bmp)?.get()?;
    Ok(r.Text()?.to_string())
}
