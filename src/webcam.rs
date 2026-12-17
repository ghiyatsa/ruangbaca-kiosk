//! Pemindai QR via webcam: ambil frame kamera, dekode QR secara lokal.
//!
//! Tidak ada gambar yang dikirim ke server. Kamera dibuat di dalam thread
//! sendiri karena `nokhwa::Camera` tidak `Send` secara default.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use nokhwa::Camera;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};

pub struct CameraFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// Isi QR bila berhasil didekode pada frame ini.
    pub decoded: Option<String>,
}

pub enum CameraMessage {
    Frame(CameraFrame),
    Error(String),
}

pub struct WebcamSession {
    pub active: Arc<AtomicBool>,
    pub receiver: Receiver<CameraMessage>,
}

impl WebcamSession {
    pub fn stop(&self) {
        self.active.store(false, Ordering::Relaxed);
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }
}

/// Mulai sesi kamera. Kamera dibuka di thread latar; kegagalan dilaporkan
/// lewat `CameraMessage::Error`.
pub fn start() -> WebcamSession {
    let active = Arc::new(AtomicBool::new(true));
    let thread_active = Arc::clone(&active);
    let (tx, receiver) = mpsc::channel();

    thread::spawn(move || {
        let format =
            RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestResolution);
        let mut camera = match Camera::new(CameraIndex::Index(0), format) {
            Ok(camera) => camera,
            Err(error) => {
                let _ = tx.send(CameraMessage::Error(format!(
                    "Kamera tidak dapat diaktifkan: {error}"
                )));
                return;
            }
        };

        if let Err(error) = camera.open_stream() {
            let _ = tx.send(CameraMessage::Error(format!(
                "Kamera tidak dapat diaktifkan: {error}"
            )));
            return;
        }

        let mut last_decode = Instant::now() - Duration::from_secs(1);
        let mut last_preview = Instant::now() - Duration::from_secs(1);

        while thread_active.load(Ordering::Relaxed) {
            let frame = match camera.frame() {
                Ok(frame) => frame,
                Err(error) => {
                    let _ = tx.send(CameraMessage::Error(format!(
                        "Gagal membaca kamera: {error}"
                    )));
                    break;
                }
            };

            let rgb = match frame.decode_image::<RgbFormat>() {
                Ok(image) => image,
                Err(_) => continue,
            };
            let (width, height) = (rgb.width(), rgb.height());
            if width == 0 || height == 0 {
                continue;
            }

            let now = Instant::now();
            let should_decode = now.duration_since(last_decode) >= Duration::from_millis(280);
            let should_preview = now.duration_since(last_preview) >= Duration::from_millis(150);

            let mut decoded = None;
            if should_decode {
                last_decode = now;
                decoded = decode_qr(&rgb);
            }

            if decoded.is_some() || should_preview {
                last_preview = now;
                let rgba = rgb_to_rgba(&rgb);
                let message = CameraMessage::Frame(CameraFrame {
                    width,
                    height,
                    rgba,
                    decoded: decoded.clone(),
                });
                if tx.send(message).is_err() {
                    break;
                }
            }

            if decoded.is_some() {
                break;
            }

            thread::sleep(Duration::from_millis(30));
        }

        let _ = camera.stop_stream();
    });

    WebcamSession { active, receiver }
}

fn decode_qr(rgb: &image::RgbImage) -> Option<String> {
    let gray = image::imageops::grayscale(rgb);
    let mut prepared = rqrr::PreparedImage::prepare(gray);
    for grid in prepared.detect_grids() {
        if let Ok((_metadata, text)) = grid.decode() {
            let text = text.trim();
            if !text.is_empty() {
                return Some(text.to_string());
            }
        }
    }
    None
}

fn rgb_to_rgba(rgb: &image::RgbImage) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((rgb.width() * rgb.height() * 4) as usize);
    for pixel in rgb.pixels() {
        pixels.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    pixels
}
