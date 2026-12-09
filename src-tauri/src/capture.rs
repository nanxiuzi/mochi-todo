use std::mem::size_of;
use std::thread;
use std::time::Duration;

use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::{HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_BITFIELDS, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_C,
    VK_CONTROL, VK_MENU, VK_SHIFT,
};

const CF_DIB: u32 = 8;
const CF_UNICODETEXT: u32 = 13;

fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(Some(HWND::default())).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let ptr = GlobalLock(HGLOBAL(handle.0)) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(HGLOBAL(handle.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn make_key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

pub fn grab_selected_text() -> Option<String> {
    let seq_before = unsafe { GetClipboardSequenceNumber() };

    let inputs = [
        make_key(VK_MENU, true),
        make_key(VK_SHIFT, true),
        make_key(VK_CONTROL, false),
        make_key(VK_C, false),
        make_key(VK_C, true),
        make_key(VK_CONTROL, true),
    ];
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }

    thread::sleep(Duration::from_millis(90));

    let seq_after = unsafe { GetClipboardSequenceNumber() };
    if seq_after == seq_before {
        return None;
    }
    read_clipboard_text().and_then(|s| {
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn read_clipboard_dib() -> Result<(i32, i32, Vec<u8>), String> {
    unsafe {
        if OpenClipboard(Some(HWND::default())).is_err() {
            return Err("无法打开剪贴板".to_string());
        }
        let res = (|| {
            let handle = GetClipboardData(CF_DIB)
                .map_err(|_| "剪贴板里没有图片：先用 Win+Shift+S 或微信截图，再点 📷".to_string())?;
            let hglobal = HGLOBAL(handle.0);
            let total_size = GlobalSize(hglobal);
            if total_size < size_of::<BITMAPINFOHEADER>() {
                return Err("剪贴板图片数据无效".to_string());
            }
            let ptr = GlobalLock(hglobal) as *const u8;
            if ptr.is_null() {
                return Err("无法读取剪贴板图片".to_string());
            }

            let parsed = (|| {
                let hdr = &*(ptr as *const BITMAPINFOHEADER);
                let w = hdr.biWidth;
                let top_down = hdr.biHeight < 0;
                let h = hdr.biHeight.abs();
                let bpp = hdr.biBitCount;
                if w <= 0 || h <= 0 || (bpp != 24 && bpp != 32) {
                    return Err(format!("不支持的图片格式 ({}x{}, {}bpp)", w, h, bpp));
                }

                let mut offset = hdr.biSize as usize;
                if hdr.biCompression == BI_BITFIELDS.0 && hdr.biSize == 40 {
                    offset += 12;
                } else if hdr.biCompression != BI_RGB.0 && hdr.biCompression != BI_BITFIELDS.0 {
                    return Err("不支持压缩位图格式".to_string());
                }

                let bytes_per_px = (bpp / 8) as usize;
                let row_stride = ((w as usize * bytes_per_px) + 3) & !3;
                if offset + row_stride * (h as usize) > total_size {
                    return Err("图片数据长度不足".to_string());
                }

                let src_base = ptr.add(offset);
                let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
                for y in 0..(h as usize) {
                    let src_y = if top_down { y } else { (h as usize) - 1 - y };
                    let row = src_base.add(src_y * row_stride);
                    for x in 0..(w as usize) {
                        let sp = row.add(x * bytes_per_px);
                        let dp = (y * (w as usize) + x) * 4;
                        bgra[dp] = *sp;
                        bgra[dp + 1] = *sp.add(1);
                        bgra[dp + 2] = *sp.add(2);
                        bgra[dp + 3] = 255;
                    }
                }
                Ok((w, h, bgra))
            })();

            let _ = GlobalUnlock(hglobal);
            parsed
        })();
        let _ = CloseClipboard();
        res
    }
}

pub fn ocr_clipboard_image() -> Result<String, String> {
    let (w, h, pixels) = read_clipboard_dib()?;

    let (final_w, final_h, final_pixels) = if w < 400 || h < 120 {
        let nw = w * 2;
        let nh = h * 2;
        let mut up = vec![0u8; (nw * nh * 4) as usize];
        for y0 in 0..h {
            for x0 in 0..w {
                let src = ((y0 * w + x0) * 4) as usize;
                let px = &pixels[src..src + 4];
                for dy in 0..2 {
                    for dx in 0..2 {
                        let dst = (((y0 * 2 + dy) * nw + (x0 * 2 + dx)) * 4) as usize;
                        up[dst..dst + 4].copy_from_slice(px);
                    }
                }
            }
        }
        (nw, nh, up)
    } else {
        (w, h, pixels)
    };

    let writer = DataWriter::new().map_err(|e| e.to_string())?;
    writer.WriteBytes(&final_pixels).map_err(|e| e.to_string())?;
    let ibuf = writer.DetachBuffer().map_err(|e| e.to_string())?;

    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &ibuf,
        BitmapPixelFormat::Bgra8,
        final_w,
        final_h,
        BitmapAlphaMode::Ignore,
    )
    .map_err(|e| format!("创建位图失败: {e}"))?;

    let engine = Language::CreateLanguage(&"zh-Hans-CN".into())
        .ok()
        .and_then(|lang| OcrEngine::TryCreateFromLanguage(&lang).ok())
        .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
        .ok_or_else(|| "未找到 Windows OCR 语言包".to_string())?;

    let ocr_res = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|e| format!("OCR 识别失败: {e}"))?;

    let lines = ocr_res.Lines().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for line in lines {
        if let Ok(t) = line.Text() {
            let s = t.to_string().trim().to_string();
            if !s.is_empty() {
                out.push(s);
            }
        }
    }

    if out.is_empty() {
        Err("图片里未识别到文字".to_string())
    } else {
        Ok(out.join("\n"))
    }
}
