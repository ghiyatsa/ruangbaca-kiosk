//! Render QR penautan akun Google dari `link_url` yang dikirim server.
//!
//! Flutter merender `qrSvg` dari server; di sini QR dibuat ulang dari `linkUrl`
//! dengan hasil yang sama dan dapat dipindai, tanpa perlu mesin render SVG.

use egui::{Color32, ColorImage, Context, TextureHandle};
use qrcode::QrCode;
use qrcode::types::Color;

/// Bangun gambar QR (hitam putih, dengan quiet zone) untuk sebuah teks/URL.
pub fn qr_color_image(
    text: &str,
    module_px: usize,
    quiet_modules: usize,
) -> Result<ColorImage, String> {
    let code = QrCode::new(text).map_err(|error| error.to_string())?;
    let modules = code.to_colors();
    let width = code.width();
    let side = (width + quiet_modules * 2) * module_px;
    let mut pixels = vec![Color32::WHITE; side * side];

    for (index, color) in modules.iter().enumerate() {
        if *color != Color::Dark {
            continue;
        }
        let module_x = index % width;
        let module_y = index / width;
        for py in 0..module_px {
            let y = (module_y + quiet_modules) * module_px + py;
            for px in 0..module_px {
                let x = (module_x + quiet_modules) * module_px + px;
                pixels[y * side + x] = Color32::BLACK;
            }
        }
    }

    Ok(ColorImage::new([side, side], pixels))
}

/// Konversi buffer RGBA (4 byte per piksel) ke `ColorImage` egui.
pub fn color_image_from_rgba(width: u32, height: u32, rgba: &[u8]) -> ColorImage {
    let pixels = rgba
        .chunks_exact(4)
        .map(|pixel| Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3]))
        .collect();
    ColorImage::new([width as usize, height as usize], pixels)
}

/// Buat atau perbarui tekstur QR di egui.
pub fn qr_texture(ctx: &Context, url: &str) -> Option<TextureHandle> {
    if url.trim().is_empty() {
        return None;
    }
    let image = qr_color_image(url, 5, 4).ok()?;
    Some(ctx.load_texture(
        "member-registration-qr",
        image,
        egui::TextureOptions::NEAREST,
    ))
}
