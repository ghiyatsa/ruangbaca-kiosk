//! Ruang Baca Kiosk — aplikasi mandiri Windows untuk layanan perpustakaan.
//!
//! Klien tipis untuk API Laravel `/api/kiosk/*`; seluruh logika bisnis dan data
//! berada di server. Aplikasi hanya menyimpan konfigurasi perangkat.

// Model API sengaja memuat field yang tidak semuanya ditampilkan di UI;
// beberapa API egui juga masih memakai `Id::new` (deprecated).
#![allow(dead_code)]
#![allow(deprecated)]

mod api;
mod config;
mod controller;
mod models;
mod platform;
mod qr;
mod state;
mod ui;
mod webcam;

use config::AppConfig;
use controller::Controller;
use ui::KioskApp;

const WINDOW_TITLE: &str = "Kiosk Ruang Baca";

fn main() -> eframe::Result<()> {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .init();

    let config = AppConfig::load();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("gagal membuat runtime Tokio");
    let handle = runtime.handle().clone();

    let (controller, receiver) = Controller::new(config.clone(), handle);
    controller.initialize();

    if config.kiosk_mode {
        platform::install_close_guard(WINDOW_TITLE);
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([1024.0, 720.0])
        .with_fullscreen(config.kiosk_mode);
    if config.kiosk_mode {
        viewport = viewport.with_always_on_top();
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |context| {
            ui::theme::apply(&context.egui_ctx);
            Ok(Box::new(KioskApp::new(controller, receiver)))
        }),
    )
}
