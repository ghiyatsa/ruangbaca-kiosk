//! Penjagaan jendela mode kiosk (fullscreen diatur lewat eframe; modul ini
//! menahan penutupan jendela sampai frasa `KELUAR` diketik).

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{install_close_guard, request_exit, take_close_request};

#[cfg(not(windows))]
pub fn install_close_guard(_title: &str) {
    log::warn!("Mode kiosk hanya didukung penuh di Windows.");
}

#[cfg(not(windows))]
pub fn request_exit() {
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn take_close_request() -> bool {
    false
}
