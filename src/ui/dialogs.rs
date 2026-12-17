//! Dialog kiosk: verifikasi Member Key, pemilih buku, klaim registrasi, dan
//! konfirmasi keluar.

use std::time::{Duration, Instant};

use chrono::Local;
use egui::{
    Context, CornerRadius, Frame, Margin, RichText, ScrollArea, Sense, Stroke, TextureOptions, Ui,
    vec2,
};

use super::theme;
use super::widgets::{
    FIELD_HEIGHT, dialog_shell, field_label, secondary_button, status_banner, switch, text_field,
    text_field_icon, text_field_suffix,
};
use crate::config::AppConfig;
use crate::models::{KioskBook, MemberClaimStatus};
use crate::state::{AppState, DialogState, Tone};
use crate::webcam;

#[derive(Debug)]
pub enum DialogAction {
    None,
    Dismiss,
    ScanPayload(String),
    ConfirmBooks(Vec<KioskBook>),
    RunBookSearch(String),
    ClaimFinalize,
    ClaimRestart,
    ExitConfirm,
}

pub fn render(ctx: &Context, state: &mut AppState, config: &AppConfig) -> DialogAction {
    match state.dialog {
        Some(DialogState::BookPicker { .. }) => render_book_picker(ctx, state),
        Some(DialogState::MemberKey { .. }) => render_member_key(ctx, state, config),
        Some(DialogState::MemberClaim { .. }) => render_claim(ctx, state),
        Some(DialogState::ExitConfirm { .. }) => render_exit(ctx, state),
        None => DialogAction::None,
    }
}

fn enter_pressed(ctx: &Context) -> bool {
    ctx.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    ..
                }
            )
        })
    })
}

fn render_member_key(ctx: &Context, state: &mut AppState, config: &AppConfig) -> DialogAction {
    let DialogState::MemberKey {
        title,
        instructions,
        hid_input,
        focus_requested,
        webcam_enabled,
        webcam_error,
        webcam_preview,
        webcam,
    } = state.dialog.as_mut().expect("member key dialog")
    else {
        return DialogAction::None;
    };

    let mut action = DialogAction::None;

    if !*focus_requested {
        let id = egui::Id::new("hid-scan-field");
        ctx.memory_mut(|memory| memory.request_focus(id));
        *focus_requested = true;
    }

    if let Some(session) = webcam.as_mut() {
        while let Ok(message) = session.receiver.try_recv() {
            match message {
                webcam::CameraMessage::Frame(frame) => {
                    if let Some(payload) = frame.decoded {
                        action = DialogAction::ScanPayload(payload);
                        session.stop();
                        *webcam_enabled = false;
                        break;
                    }
                    *webcam_preview = Some((frame.width, frame.height, frame.rgba));
                }
                webcam::CameraMessage::Error(error) => {
                    *webcam_error = Some(error);
                    session.stop();
                    *webcam_enabled = false;
                }
            }
        }
    }

    let enter = enter_pressed(ctx);
    let (payload, dismissed) = dialog_shell(
        ctx,
        "member-key-dialog",
        theme::icons::QR_CODE,
        title,
        520.0,
        true,
        |ui| {
            let mut payload: Option<String> = None;
            ui.label(
                RichText::new(instructions.as_str())
                    .size(13.5)
                    .color(theme::MUTED),
            );
            ui.add_space(18.0);

            field_label(ui, "Scanner USB / HID", false);
            ui.add_space(6.0);
            let (scan, send_clicked) = text_field_suffix(
                ui,
                hid_input,
                "Scan Member Key di sini",
                Some(theme::icons::QR_SCANNER),
                Some(theme::icons::ARROW_FORWARD),
                FIELD_HEIGHT,
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Scanner USB: arahkan QR ke alat, isian akan terkirim otomatis.")
                    .size(12.0)
                    .color(theme::MUTED),
            );

            let ready = !hid_input.trim().is_empty();
            if ready && (enter || send_clicked || scan.lost_focus()) {
                payload = Some(hid_input.trim().to_string());
                hid_input.clear();
            }

            if payload.is_none() && config.enable_webcam_scanner {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Atau gunakan kamera")
                            .font(theme::semibold(12.5))
                            .color(theme::MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if switch(ui, webcam_enabled) {
                            if *webcam_enabled {
                                *webcam_error = None;
                                *webcam_preview = None;
                                *webcam = Some(webcam::start());
                            } else if let Some(session) = webcam.as_mut() {
                                session.stop();
                            }
                        }
                    });
                });

                if *webcam_enabled {
                    ui.add_space(10.0);
                    if let Some(error) = webcam_error.as_ref() {
                        status_banner(ui, Tone::Error, None, error);
                    } else if let Some((width, height, pixels)) = webcam_preview.as_ref() {
                        let image = crate::qr::color_image_from_rgba(*width, *height, pixels);
                        let texture =
                            ctx.load_texture("webcam-preview", image, TextureOptions::LINEAR);
                        let available = ui.available_width();
                        ui.add(
                            egui::Image::new(&texture)
                                .fit_to_exact_size(vec2(available, available * 0.75)),
                        );
                    } else {
                        ui.label(
                            RichText::new("Menyiapkan kamera...")
                                .size(13.0)
                                .color(theme::MUTED),
                        );
                    }
                }
            }
            payload
        },
    );

    if let Some(payload) = payload {
        return DialogAction::ScanPayload(payload);
    }
    if dismissed {
        return DialogAction::Dismiss;
    }
    action
}

fn render_book_picker(ctx: &Context, state: &mut AppState) -> DialogAction {
    let DialogState::BookPicker {
        query,
        results,
        selected,
        loading,
        error,
        generation,
        last_requested,
        changed_at,
    } = state.dialog.as_mut().expect("book picker dialog")
    else {
        return DialogAction::None;
    };

    let enter = enter_pressed(ctx);
    let debounce_done = changed_at.is_some_and(|at| at.elapsed() >= Duration::from_millis(350));

    let mut confirmed: Option<Vec<KioskBook>> = None;
    let mut search: Option<String> = None;
    let (_, dismissed) = dialog_shell(
        ctx,
        "book-picker-dialog",
        theme::icons::SEARCH,
        "Cari & pilih buku",
        680.0,
        false,
        |ui| {
            let mut current = query.clone();
            let response = text_field_icon(
                ui,
                &mut current,
                "Ketik judul, penulis, atau ISBN lalu Enter",
                Some(theme::icons::SEARCH),
                FIELD_HEIGHT,
            );
            if response.changed() {
                *query = current;
                *changed_at = Some(Instant::now());
            }
            ui.add_space(12.0);

            if let Some(message) = error.as_ref() {
                status_banner(ui, Tone::Error, None, message);
                ui.add_space(10.0);
            }

            ScrollArea::vertical()
                .max_height(320.0)
                .min_scrolled_height(240.0)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    if *loading {
                        ui.vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(RichText::new("Mencari buku...").color(theme::MUTED));
                        });
                    } else if results.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(
                                RichText::new("Belum ada hasil. Ketik kata kunci untuk mencari.")
                                    .color(theme::MUTED),
                            );
                        });
                    } else {
                        for book in results.iter() {
                            let is_selected = selected.contains(&book.id);
                            if book_tile(ui, book, is_selected) {
                                if is_selected {
                                    selected.remove(&book.id);
                                } else {
                                    selected.insert(book.id);
                                }
                            }
                            ui.add_space(8.0);
                        }
                    }
                });

            if enter || (debounce_done && last_requested.as_str() != query.as_str()) {
                *last_requested = query.clone();
                *changed_at = None;
                *generation = generation.wrapping_add(1);
                *loading = true;
                search = Some(query.clone());
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} buku dipilih", selected.len()))
                        .size(13.0)
                        .color(theme::MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let confirm =
                        egui::Button::new(RichText::new("Gunakan").font(theme::semibold(15.0)))
                            .fill(theme::PRIMARY)
                            .corner_radius(14.0)
                            .min_size(vec2(130.0, 44.0));
                    if ui.add_enabled(!selected.is_empty(), confirm).clicked() {
                        confirmed = Some(
                            results
                                .iter()
                                .filter(|book| selected.contains(&book.id))
                                .cloned()
                                .collect(),
                        );
                    }
                    ui.add_space(8.0);
                    if secondary_button(ui, "Batal", true, 110.0) {
                        search = None;
                    }
                });
            });
        },
    );

    if let Some(chosen) = confirmed {
        return DialogAction::ConfirmBooks(chosen);
    }
    if let Some(query) = search {
        return DialogAction::RunBookSearch(query);
    }
    if dismissed {
        return DialogAction::Dismiss;
    }
    DialogAction::None
}

/// Satu baris buku pada dialog pemilih, setara `_BookTile` Flutter: kartu
/// radius 14, sampul 48x64, teks tiga baris, dan checkbox di kanan. Seluruh
/// kartu dapat diklik.
fn book_tile(ui: &mut Ui, book: &KioskBook, is_selected: bool) -> bool {
    let fill = if is_selected {
        theme::PRIMARY.gamma_multiply(0.06)
    } else {
        theme::SURFACE
    };
    let stroke_color = if is_selected {
        theme::PRIMARY.gamma_multiply(0.45)
    } else {
        theme::BORDER
    };

    let mut clicked = false;
    let card = Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke_color))
        .corner_radius(14.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                book_cover(ui);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(RichText::new(&book.title).font(theme::bold(14.5)));
                    ui.label(
                        RichText::new(book.authors_label())
                            .size(12.5)
                            .color(theme::MUTED),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {} tersedia dari {}",
                            book.identifier_label(),
                            book.available_items_count,
                            book.items_count
                        ))
                        .size(12.0)
                        .color(theme::SOFT),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut checked = is_selected;
                    if ui.checkbox(&mut checked, "").clicked() {
                        clicked = true;
                    }
                });
            });
        });

    // Klik di area kartu (selain checkbox) juga menoggle pilihan.
    let tile = ui.interact(
        card.response.rect,
        ui.id().with(("book-tile", book.id)),
        Sense::click(),
    );
    if tile.clicked() {
        clicked = true;
    }
    if tile.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    clicked
}

/// Sampul buku 48x64 radius 8; memakai placeholder abu-abu selama gambar
/// belum dimuat, sama seperti `_CoverFallback` Flutter.
fn book_cover(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(48.0, 64.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), theme::SOFT_PANEL);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        theme::icons::MENU_BOOK.to_string(),
        theme::icon_font(22.0),
        theme::SOFT,
    );
}

fn render_claim(ctx: &Context, state: &mut AppState) -> DialogAction {
    let DialogState::MemberClaim {
        claim,
        seconds_remaining,
        polling,
        finalizing,
        last_poll: _,
    } = state.dialog.as_mut().expect("member claim dialog")
    else {
        return DialogAction::None;
    };

    if let Some(expires) = claim.expires_at {
        let remaining = (expires - Local::now()).num_seconds();
        if remaining <= 0 && claim.status == MemberClaimStatus::Pending {
            *seconds_remaining = 0;
            claim.status = MemberClaimStatus::Expired;
        } else {
            *seconds_remaining = remaining.max(0);
        }
    }

    let is_pending = claim.status == MemberClaimStatus::Pending;
    let is_completed = claim.status.is_completed();
    let minutes = *seconds_remaining / 60;
    let seconds = *seconds_remaining % 60;
    let countdown = format!("{minutes:02}:{seconds:02}");
    let low_time = *seconds_remaining < 60 && is_pending;
    let approval_pending = claim.approval_pending;
    let last_error = claim.last_error_message.clone().unwrap_or_default();
    let link_url = claim.link_url.clone();
    let status_label = match claim.status {
        MemberClaimStatus::Pending => "MENUNGGU SCAN".to_string(),
        MemberClaimStatus::Linked | MemberClaimStatus::Claimed => "TERHUBUNG".to_string(),
        MemberClaimStatus::Expired => "KEDALUWARSA".to_string(),
        other => other.label().to_uppercase(),
    };
    let _ = (&*polling, &*finalizing);

    let title = if is_completed {
        if approval_pending {
            "Pendaftaran Terkirim!"
        } else {
            "Pendaftaran Berhasil!"
        }
    } else if claim.status == MemberClaimStatus::Expired {
        "QR Kedaluwarsa"
    } else {
        "Tautkan Akun Google"
    };
    let subtitle = if is_completed {
        if approval_pending {
            "Akun Google telah terhubung. Akun menunggu persetujuan admin sebelum dapat digunakan meminjam."
        } else {
            "Akun Google Anda telah terhubung dengan data pendaftaran."
        }
    } else if claim.status == MemberClaimStatus::Expired {
        "Batas waktu penautan telah habis. Buat QR baru untuk mencoba lagi."
    } else {
        "Pindai QR ini dengan ponsel untuk masuk memakai Google dan menyelesaikan pendaftaran."
    };

    let mut finished = false;
    let mut restart = false;
    let (_, dismissed) =
        dialog_shell(
            ctx,
            "member-claim-dialog",
            theme::icons::PERSON_ADD,
            title,
            560.0,
            true,
            |ui| {
                ui.vertical_centered(|ui| {
                Frame::new()
                    .fill(theme::PRIMARY.gamma_multiply(0.10))
                    .stroke(Stroke::new(1.0, theme::PRIMARY.gamma_multiply(0.4)))
                    .corner_radius(999.0)
                    .inner_margin(Margin::symmetric(16, 7))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&status_label)
                                .font(theme::semibold(11.5))
                                .color(theme::PRIMARY),
                        );
                    });
                ui.add_space(14.0);
                ui.label(RichText::new(title).font(theme::bold(23.0)));
                ui.add_space(6.0);
                ui.label(RichText::new(subtitle).size(13.5).color(theme::MUTED));
                ui.add_space(18.0);

                if is_pending {
                    if let Some(url) = link_url.as_deref() {
                        if let Some(texture) = crate::qr::qr_texture(ctx, url) {
                            let border = if low_time { theme::DANGER } else { theme::PRIMARY };
                            Frame::new()
                                .fill(theme::SURFACE)
                                .stroke(Stroke::new(2.0, border))
                                .corner_radius(18.0)
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Image::new(&texture)
                                            .fit_to_exact_size(vec2(220.0, 220.0)),
                                    );
                                });
                        }
                    }
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(countdown)
                            .font(theme::bold(40.0))
                            .color(if low_time { theme::DANGER } else { theme::PRIMARY }),
                    );
                    ui.label(RichText::new("Scan sekarang").size(13.0).color(theme::MUTED));
                }

                if is_completed {
                    ui.label(theme::icon(
                        if approval_pending {
                            theme::icons::LOCK_CLOCK
                        } else {
                            theme::icons::CHECK_CIRCLE
                        },
                        48.0,
                        if approval_pending {
                            theme::WARNING
                        } else {
                            theme::SUCCESS
                        },
                    ));
                    ui.add_space(8.0);
                    status_banner(
                        ui,
                        if approval_pending {
                            Tone::Warning
                        } else {
                            Tone::Success
                        },
                        Some(if approval_pending {
                            "Menunggu persetujuan admin"
                        } else {
                            "Akun Google berhasil ditautkan"
                        }),
                        if approval_pending {
                            "Petugas akan memverifikasi pendaftaran. Simpan nomor WhatsApp untuk \
                             informasi selanjutnya."
                        } else {
                            "Data pendaftaran sudah terhubung dengan akun Google."
                        },
                    );
                }

                if !last_error.is_empty() {
                    ui.add_space(12.0);
                    status_banner(ui, Tone::Error, Some("Penautan belum berhasil"), &last_error);
                }
                ui.add_space(20.0);
            });

                if is_completed {
                    let button =
                        egui::Button::new(RichText::new("Selesai").font(theme::semibold(15.0)))
                            .fill(theme::PRIMARY)
                            .corner_radius(14.0)
                            .min_size(vec2(ui.available_width(), 46.0));
                    if ui.add(button).clicked() {
                        finished = true;
                    }
                } else if claim.status == MemberClaimStatus::Expired {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 12.0) / 2.0;
                        if secondary_button(ui, "Tutup", true, width) {
                            finished = true;
                        }
                        let button = egui::Button::new(
                            RichText::new("Buat QR Baru").font(theme::semibold(15.0)),
                        )
                        .fill(theme::PRIMARY)
                        .corner_radius(14.0)
                        .min_size(vec2(width, 46.0));
                        if ui.add(button).clicked() {
                            restart = true;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 12.0) / 2.0;
                        if secondary_button(ui, "Batalkan", true, width) {
                            finished = true;
                        }
                        if secondary_button(ui, "Tutup", true, width) {
                            finished = true;
                        }
                    });
                }
            },
        );

    if restart {
        return DialogAction::ClaimRestart;
    }
    if finished {
        return DialogAction::ClaimFinalize;
    }
    if dismissed {
        return DialogAction::Dismiss;
    }
    DialogAction::None
}

fn render_exit(ctx: &Context, state: &mut AppState) -> DialogAction {
    let DialogState::ExitConfirm { phrase } = state.dialog.as_mut().expect("exit dialog") else {
        return DialogAction::None;
    };
    let matches = phrase.trim().eq_ignore_ascii_case("KELUAR");
    let enter = enter_pressed(ctx);

    let mut confirmed = false;
    let (_, dismissed) = dialog_shell(
        ctx,
        "exit-confirm-dialog",
        theme::icons::WARNING,
        "Keluar dari mode kiosk?",
        440.0,
        false,
        |ui| {
            ui.label(
                RichText::new(
                    "Aplikasi akan tertutup dan layanan mandiri tidak lagi tersedia sampai kiosk \
                     dijalankan kembali.",
                )
                .size(13.5)
                .color(theme::MUTED),
            );
            ui.add_space(16.0);
            field_label(ui, "Ketik \"KELUAR\" untuk mengonfirmasi", false);
            ui.add_space(6.0);
            text_field(ui, phrase, "KELUAR", FIELD_HEIGHT);
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 12.0) / 2.0;
                if secondary_button(ui, "Batal", true, width) {
                    confirmed = false;
                }
                let button = egui::Button::new(RichText::new("Keluar").font(theme::semibold(15.0)))
                    .fill(theme::DANGER)
                    .corner_radius(14.0)
                    .min_size(vec2(width, 46.0));
                if ui.add_enabled(matches, button).clicked() || (matches && enter) {
                    confirmed = true;
                }
            });
        },
    );

    if confirmed {
        return DialogAction::ExitConfirm;
    }
    if dismissed {
        return DialogAction::Dismiss;
    }
    DialogAction::None
}
