//! Tampilan layanan kiosk: menu, layar utama, dan formulir.

use std::time::{Duration, Instant};

use chrono::Timelike;
use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, pos2, vec2,
};

use super::theme;
use super::widgets::{
    action_button_icon, field_label, icon_tile, icon_tile_alpha, logo, multiline_field,
    outlined_button, secondary_button, soft_panel, status_banner, text_field_icon,
    text_icon_button,
};
use crate::controller::Controller;
use crate::models::SelectOption;
use crate::state::{AppState, DialogState, Menu, SearchTarget, Tone};

const DAYS: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];
const MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

const FIELD_HEIGHT: f32 = crate::ui::widgets::FIELD_HEIGHT;
const ALLOWED_DOMAINS: [&str; 2] = ["mhs.unimal.ac.id", "unimal.ac.id"];

fn is_valid_whatsapp(input: &str) -> bool {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    let rest = if let Some(stripped) = digits.strip_prefix("62") {
        stripped
    } else {
        digits.strip_prefix('0').unwrap_or(&digits)
    };
    let bytes = rest.as_bytes();
    if bytes.len() < 9 || bytes[0] != b'8' || !(b'1'..=b'9').contains(&bytes[1]) {
        return false;
    }
    (7..=11).contains(&(bytes.len() - 2))
}

#[derive(Debug)]
pub enum ViewAction {
    None,
    SelectMenu(Menu),
    CloseMenu,
    OpenExit,
    VisitManual,
    VisitQuick,
    Register,
    PickBooks,
    Borrow,
    Return,
}

pub fn menu_glyph(menu: Menu) -> char {
    match menu {
        Menu::Visit => theme::icons::ASSIGNMENT,
        Menu::Member => theme::icons::PERSON_ADD,
        Menu::Borrow => theme::icons::BOOK,
        Menu::ReturnBook => theme::icons::ASSIGNMENT_RETURN,
    }
}

pub fn menu_panel(ui: &mut Ui, state: &mut AppState) -> ViewAction {
    let mut action = ViewAction::None;
    ui.set_min_size(ui.available_size());
    ui.spacing_mut().item_spacing.y = 0.0;

    ui.horizontal(|ui| {
        let response = logo(ui, 38.0);
        if response.clicked() {
            state.logo_press = None;
        }
        if response.is_pointer_button_down_on() {
            state.logo_press.get_or_insert_with(Instant::now);
        } else if state.logo_press.take().is_some() {
            // Klik biasa membatalkan; long press ditangani di App::logic.
        }
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(theme::BRAND_NAME).font(theme::bold(14.5)));
            ui.add_space(2.0);
            ui.label(
                RichText::new("Layanan Mandiri")
                    .size(11.5)
                    .color(theme::SOFT),
            );
        });
    });
    ui.add_space(18.0);

    for menu in Menu::ALL {
        if menu_button(ui, menu, state.active_menu == Some(menu)) {
            action = ViewAction::SelectMenu(menu);
        }
        ui.add_space(12.0);
    }

    // Panel pintasan menempel di dasar sidebar seperti `Spacer` + panel
    // Flutter, bukan mengikuti menu terakhir.
    let help_text = "Alt+1 Buku Tamu · Alt+2 Daftar · Alt+3 Pinjam · Alt+4 Kembali\n\
                     Esc kembali ke layar utama";
    let inner_width = (ui.available_width() - 24.0).max(80.0);
    let help_galley = ui.painter().layout(
        help_text.to_owned(),
        egui::FontId::proportional(12.0),
        theme::SOFT,
        inner_width,
    );
    let panel_height = 24.0 + 15.0 + 6.0 + help_galley.size().y;
    let spacer = (ui.available_height() - panel_height).max(0.0);
    ui.add_space(spacer);

    soft_panel(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new("Pintasan")
                .font(theme::bold(12.0))
                .color(theme::MUTED),
        );
        ui.add_space(6.0);
        ui.label(RichText::new(help_text).size(12.0).color(theme::SOFT));
    });
    action
}

fn menu_button(ui: &mut Ui, menu: Menu, active: bool) -> bool {
    let fill = if active {
        theme::PRIMARY.gamma_multiply(0.08)
    } else {
        theme::SOFT_PANEL
    };
    let stroke = Stroke::new(
        1.0,
        if active {
            theme::PRIMARY.gamma_multiply(0.35)
        } else {
            theme::BORDER
        },
    );
    let response = Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(16.0)
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                icon_tile(ui, menu_glyph(menu), 20.0, 40.0, true);
                ui.add_space(14.0);
                let text_width = (ui.available_width() - 34.0).max(60.0);
                ui.allocate_ui_with_layout(
                    vec2(text_width, 40.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.add_space(1.0);
                        ui.label(RichText::new(menu.label()).font(theme::bold(15.5)));
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(menu.description())
                                .size(12.5)
                                .color(theme::MUTED),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(theme::icon(
                        theme::icons::CHEVRON_RIGHT,
                        22.0,
                        if active { theme::PRIMARY } else { theme::SOFT },
                    ));
                });
            });
        })
        .response
        .interact(Sense::click());
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn attract(ui: &mut Ui, state: &AppState) {
    ui.add_space(8.0);
    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
        let session = state.bootstrap().map(|b| &b.session);
        let open = session.map(|s| s.within_operating_hours).unwrap_or(true);
        let open_time = session
            .map(|s| s.operating_open_time.as_str())
            .unwrap_or("--:--");
        let close_time = session
            .map(|s| s.operating_close_time.as_str())
            .unwrap_or("--:--");
        open_badge(ui, open, open_time, close_time);
    });

    // Dua Spacer yang sama besar seperti Column Flutter: sisa ruang dibagi
    // antara blok tengah dan baris statistik di bawah.
    let body_height = 340.0 + 145.0;
    let spacer = ((ui.available_height() - 8.0 - body_height) / 2.0).max(0.0);

    ui.add_space(spacer);
    ui.vertical_centered(|ui| {
        logo(ui, 76.0);
        ui.add_space(20.0);

        let hour = state.now.hour();
        let greeting = if hour < 11 {
            "Selamat Pagi"
        } else if hour < 15 {
            "Selamat Siang"
        } else if hour < 18 {
            "Selamat Sore"
        } else {
            "Selamat Malam"
        };
        ui.label(RichText::new(format!("{greeting}, Silakan Mulai")).font(theme::bold(28.0)));
        ui.add_space(8.0);
        ui.label(
            RichText::new("Pilih salah satu layanan mandiri di sebelah kiri untuk memulai.")
                .size(15.0)
                .color(theme::MUTED),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(theme::BRAND_AFFILIATION)
                .size(12.5)
                .color(theme::SOFT),
        );
        ui.add_space(24.0);

        clock_card(ui, state);
    });

    ui.add_space(spacer);
    ui.vertical_centered(|ui| {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            "STATISTIK HARI INI",
            0.0,
            egui::TextFormat {
                font_id: theme::bold(11.5),
                color: theme::SOFT,
                extra_letter_spacing: 1.1,
                ..Default::default()
            },
        );
        ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
    });
    ui.add_space(10.0);

    let stats = state.bootstrap().map(|b| &b.stats);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let width = ((ui.available_width() - 24.0) / 3.0).floor();
        stat_card(
            ui,
            width,
            theme::icons::GROUPS,
            stats.map(|s| s.today_visits).unwrap_or(0),
            "Kunjungan",
        );
        stat_card(
            ui,
            width,
            theme::icons::BOOK,
            stats.map(|s| s.today_borrowed).unwrap_or(0),
            "Peminjaman",
        );
        stat_card(
            ui,
            width,
            theme::icons::ASSIGNMENT_RETURN,
            stats.map(|s| s.today_returned).unwrap_or(0),
            "Pengembalian",
        );
    });
    ui.add_space(8.0);
}

fn open_badge(ui: &mut Ui, open: bool, open_time: &str, close_time: &str) {
    let color = if open { theme::SUCCESS } else { theme::WARNING };
    let glyph = if open {
        theme::icons::LOCK_OPEN
    } else {
        theme::icons::LOCK_CLOCK
    };
    let text = format!(
        "{} {}–{}",
        if open { "Buka" } else { "Di Luar Jam" },
        open_time,
        close_time
    );
    let icon_galley = ui
        .painter()
        .layout_no_wrap(glyph.to_string(), theme::icon_font(15.0), color);
    let text_galley = ui
        .painter()
        .layout_no_wrap(text, theme::semibold(12.5), color);
    let height = 31.0;
    let icon_width = icon_galley.size().x;
    let width = 14.0 + icon_width + 6.0 + text_galley.size().x + 14.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(255), color.gamma_multiply(0.10));
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(255),
        Stroke::new(1.0, color.gamma_multiply(0.35)),
        StrokeKind::Inside,
    );
    let start_x = rect.left() + 14.0;
    let icon_y = rect.center().y - icon_galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(start_x, icon_y), icon_galley, color);
    let text_y = rect.center().y - text_galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(start_x + icon_width + 6.0, text_y), text_galley, color);
}

fn clock_card(ui: &mut Ui, state: &AppState) {
    use chrono::Datelike;

    let mut job = egui::text::LayoutJob::default();
    job.append(
        &format!(
            "{:02}:{:02}:{:02}",
            state.now.hour(),
            state.now.minute(),
            state.now.second()
        ),
        0.0,
        egui::TextFormat {
            font_id: theme::bold(46.0),
            color: theme::PRIMARY,
            extra_letter_spacing: 2.0,
            ..Default::default()
        },
    );
    let time_galley = ui.painter().layout_job(job);
    let date_label = format!(
        "{}, {} {} {}",
        DAYS[state.now.weekday().num_days_from_monday() as usize],
        state.now.day(),
        MONTHS[(state.now.month() - 1) as usize],
        state.now.year()
    );
    let date_galley =
        ui.painter()
            .layout_no_wrap(date_label, egui::FontId::proportional(14.0), theme::MUTED);

    let width = time_galley.size().x.max(date_galley.size().x) + 56.0;
    let height = time_galley.size().y + 4.0 + date_galley.size().y + 36.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(20), theme::SURFACE);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );

    let time_pos = pos2(
        rect.center().x - time_galley.size().x / 2.0,
        rect.top() + 18.0,
    );
    ui.painter()
        .galley(time_pos, time_galley.clone(), theme::PRIMARY);
    let date_pos = pos2(
        rect.center().x - date_galley.size().x / 2.0,
        rect.top() + 18.0 + time_galley.size().y + 4.0,
    );
    ui.painter().galley(date_pos, date_galley, theme::MUTED);
}

fn stat_card(ui: &mut Ui, width: f32, glyph: char, value: i64, label: &str) {
    let height = 118.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(16), theme::SURFACE);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );

    let icon_galley =
        ui.painter()
            .layout_no_wrap(glyph.to_string(), theme::icon_font(22.0), theme::PRIMARY);
    let value_galley =
        ui.painter()
            .layout_no_wrap(value.to_string(), theme::bold(24.0), theme::TEXT);
    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(12.5),
        theme::MUTED,
    );

    let draw_centered = |galley: std::sync::Arc<egui::Galley>, y: f32| {
        ui.painter().galley(
            pos2(rect.center().x - galley.size().x / 2.0, y),
            galley,
            theme::TEXT,
        );
    };
    draw_centered(icon_galley, rect.top() + 16.0);
    draw_centered(value_galley, rect.top() + 46.0);
    draw_centered(label_galley, rect.top() + 81.0);
}

fn option_label(options: &[SelectOption], value: &Option<String>, placeholder: &str) -> String {
    value
        .as_deref()
        .and_then(|value| options.iter().find(|option| option.value == value))
        .map(|option| option.label.clone())
        .unwrap_or_else(|| placeholder.to_string())
}

fn combo_field(
    ui: &mut Ui,
    _id: &str,
    options: &[SelectOption],
    value: &mut Option<String>,
    placeholder: &str,
) -> bool {
    let mut changed = false;
    let label = option_label(options, value, placeholder);
    let color = if value.is_some() {
        theme::TEXT
    } else {
        theme::MUTED
    };

    let width = ui.available_width().max(80.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, FIELD_HEIGHT), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), response.id.with("popup"));
    ui.painter()
        .rect_filled(rect, CornerRadius::same(14), theme::SURFACE);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(
            if open { 1.6 } else { 1.0 },
            if open { theme::PRIMARY } else { theme::BORDER },
        ),
        StrokeKind::Inside,
    );

    let text_galley = ui
        .painter()
        .layout_no_wrap(label, egui::FontId::proportional(16.0), color);
    let text_y = rect.center().y - text_galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(rect.left() + 18.0, text_y), text_galley, color);

    let arrow = ui.painter().layout_no_wrap(
        theme::icons::ARROW_DROP_DOWN.to_string(),
        theme::icon_font(24.0),
        theme::MUTED,
    );
    ui.painter().galley(
        pos2(
            rect.right() - 14.0 - arrow.size().x,
            rect.center().y - arrow.size().y / 2.0,
        ),
        arrow,
        theme::MUTED,
    );

    response.clone().on_hover_cursor(CursorIcon::PointingHand);

    egui::Popup::menu(&response)
        .width(width)
        .gap(4.0)
        .frame(
            Frame::new()
                .fill(theme::SURFACE)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha(48),
                })
                .corner_radius(8.0)
                .inner_margin(Margin::symmetric(0, 6)),
        )
        .show(|ui| {
            ui.set_min_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            for option in options {
                let selected = value.as_deref() == Some(option.value.as_str());
                let label = RichText::new(&option.label).size(15.0).color(if selected {
                    theme::PRIMARY_DARK
                } else {
                    theme::TEXT
                });
                let button = egui::Button::new(label)
                    .fill(if selected {
                        theme::PRIMARY.gamma_multiply(0.10)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(0.0)
                    .min_size(vec2(width, 48.0));
                if ui.add(button).clicked() {
                    *value = Some(option.value.clone());
                    changed = true;
                    ui.close();
                }
            }
        });

    changed
}

fn two_columns(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.columns(2, |columns| {
            columns[0].set_width(columns[0].available_width());
            columns[1].set_width(columns[1].available_width());
            left(&mut columns[0]);
            right(&mut columns[1]);
        });
    });
}

fn field(ui: &mut Ui, label: &str, required: bool, add_contents: impl FnOnce(&mut Ui)) {
    field_label(ui, label, required);
    ui.add_space(6.0);
    add_contents(ui);
}

/// Chip pilihan seperti `ChoiceChip` Material 3 di Flutter.
fn choice_chip(ui: &mut Ui, label: &str, selected: bool) -> bool {
    let text_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(13.5),
        theme::TEXT,
    );
    let check_width = if selected { 16.0 + 6.0 } else { 0.0 };
    let height = 32.0;
    let width = 14.0 + check_width + text_galley.size().x + 14.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());

    let border = if selected {
        theme::PRIMARY.gamma_multiply(0.35)
    } else {
        theme::BORDER
    };
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(8),
        if selected {
            theme::PRIMARY.gamma_multiply(0.10)
        } else {
            theme::SURFACE
        },
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );

    let mut x = rect.left() + 14.0;
    if selected {
        let galley = ui.painter().layout_no_wrap(
            theme::icons::CHECK.to_string(),
            theme::icon_font(16.0),
            theme::PRIMARY,
        );
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter().galley(pos2(x, y), galley, theme::PRIMARY);
        x += check_width;
    }
    let y = rect.center().y - text_galley.size().y / 2.0;
    ui.painter().galley(pos2(x, y), text_galley, theme::TEXT);

    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn visit_form(
    ui: &mut Ui,
    state: &mut AppState,
    _controller: &Controller,
    visitor_options: &[SelectOption],
    purpose_options: &[SelectOption],
    offline: bool,
) -> ViewAction {
    let mut action = ViewAction::None;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
    ScrollArea::vertical()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Jalur cepat anggota: scan Member Key, tanpa mengisi form.
            Frame::new()
                .fill(theme::PRIMARY.gamma_multiply(0.06))
                .stroke(Stroke::new(1.0, theme::PRIMARY.gamma_multiply(0.35)))
                .corner_radius(18.0)
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        icon_tile_alpha(ui, theme::icons::QR_SCANNER, 24.0, 44.0, true, 0.14);
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Punya akun anggota? Lewat sini")
                                    .font(theme::bold(16.0)),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new("Scan Member Key, data Anda terisi otomatis.")
                                    .size(13.0)
                                    .color(theme::MUTED),
                            );
                        });
                    });
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("Tujuan kunjungan")
                            .font(theme::semibold(12.5))
                            .color(theme::MUTED),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for option in purpose_options {
                            let selected = state.visit.quick_purpose == option.value;
                            if choice_chip(ui, &option.label, selected) {
                                state.visit.quick_purpose = option.value.clone();
                            }
                        }
                    });
                    ui.add_space(16.0);
                    if action_button_icon(
                        ui,
                        theme::icons::QR_CODE,
                        "Scan & Catat Kehadiran",
                        "Menyimpan...",
                        false,
                        !offline,
                    ) {
                        action = ViewAction::VisitQuick;
                    }
                });

            ui.add_space(22.0);
            ui.label(RichText::new("Atau isi form manual").font(theme::bold(15.5)));
            ui.add_space(3.0);
            ui.label(
                RichText::new("Untuk pengunjung umum atau yang belum punya akun anggota.")
                    .size(12.5)
                    .color(theme::MUTED),
            );
            ui.add_space(16.0);

            if let Some(error) = state.visit.error.as_ref() {
                status_banner(ui, Tone::Error, None, error);
                ui.add_space(16.0);
            }

            two_columns(
                ui,
                |ui| {
                    field(ui, "Nama Lengkap", true, |ui| {
                        text_field_icon(
                            ui,
                            &mut state.visit.name,
                            "Nama lengkap",
                            Some(theme::icons::PERSON),
                            FIELD_HEIGHT,
                        );
                    });
                    if state.visit.field_errors.iter().any(|e| e.contains("Nama")) {
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new("Nama wajib diisi.")
                                .size(12.0)
                                .color(theme::DANGER),
                        );
                    }
                },
                |ui| {
                    field(ui, "Jenis Pengunjung", true, |ui| {
                        let changed = combo_field(
                            ui,
                            "visitor-type",
                            visitor_options,
                            &mut state.visit.visitor_type,
                            "Pilih jenis",
                        );
                        if changed {
                            state.visit.identity.clear();
                            state.visit.institution.clear();
                        }
                    });
                },
            );
            ui.add_space(16.0);

            let requires_identity = state
                .visit
                .visitor_type
                .as_deref()
                .is_some_and(|value| value != "umum");
            let is_public = state.visit.visitor_type.as_deref() == Some("umum");
            let identity_field = |ui: &mut Ui| {
                if requires_identity {
                    field(ui, "NIM / NIP", false, |ui| {
                        text_field_icon(
                            ui,
                            &mut state.visit.identity,
                            "Nomor identitas (6–30 digit)",
                            Some(theme::icons::BADGE),
                            FIELD_HEIGHT,
                        );
                    });
                } else if is_public {
                    field(ui, "Instansi", false, |ui| {
                        text_field_icon(
                            ui,
                            &mut state.visit.institution,
                            "Asal instansi",
                            Some(theme::icons::APARTMENT),
                            FIELD_HEIGHT,
                        );
                    });
                }
            };
            let mut phone_field = |ui: &mut Ui| {
                field(ui, "No. Telepon", false, |ui| {
                    text_field_icon(
                        ui,
                        &mut state.visit.phone,
                        "08xxxxxxxxxx",
                        Some(theme::icons::PHONE),
                        FIELD_HEIGHT,
                    );
                });
            };
            if requires_identity || is_public {
                two_columns(ui, identity_field, phone_field);
            } else {
                phone_field(ui);
            }
            ui.add_space(16.0);

            field(ui, "Tujuan Kunjungan", true, |ui| {
                combo_field(
                    ui,
                    "visit-purpose",
                    purpose_options,
                    &mut state.visit.purpose,
                    "Pilih tujuan",
                );
            });
            ui.add_space(16.0);

            field(ui, "Catatan (opsional)", false, |ui| {
                multiline_field(
                    ui,
                    &mut state.visit.notes,
                    "Keterangan tambahan (min. 10 karakter bila diisi)",
                    74.0,
                );
            });
            ui.add_space(22.0);

            if action_button_icon(
                ui,
                theme::icons::SAVE,
                "Simpan Kunjungan",
                "Menyimpan...",
                state.visit.submitting,
                !offline,
            ) {
                action = ViewAction::VisitManual;
            }
        });
    action
}

pub fn member_form(
    ui: &mut Ui,
    state: &mut AppState,
    _controller: &Controller,
    offline: bool,
) -> ViewAction {
    let mut action = ViewAction::None;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
    ScrollArea::vertical()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(error) = state.member.error.as_ref() {
                status_banner(ui, Tone::Error, None, error);
                ui.add_space(16.0);
            }
            status_banner(
                ui,
                Tone::Info,
                None,
                "Isi data berikut, lalu pindai QR yang muncul dengan ponsel untuk menautkan akun Google Anda.",
            );
            ui.add_space(18.0);

            field(ui, "Nama Lengkap", true, |ui| {
                text_field_icon(
                    ui,
                    &mut state.member.name,
                    "Nama lengkap",
                    Some(theme::icons::PERSON),
                    FIELD_HEIGHT,
                );
            });
            ui.add_space(16.0);

            field(ui, "Email Kampus", true, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let total = ui.available_width();
                    let remaining = (total - 12.0 - 16.0).max(80.0);
                    let local_width = (remaining * 3.0 / 7.0).floor();
                    let domain_width = (remaining - local_width).floor();
                    ui.allocate_ui_with_layout(
                        vec2(local_width, FIELD_HEIGHT),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_width(local_width);
                            text_field_icon(
                                ui,
                                &mut state.member.local_part,
                                "nama",
                                Some(theme::icons::ALTERNATE_EMAIL),
                                FIELD_HEIGHT,
                            );
                        },
                    );
                    ui.label(RichText::new("@").size(18.0).color(theme::TEXT));
                    ui.allocate_ui_with_layout(
                        vec2(domain_width, FIELD_HEIGHT),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_width(domain_width);
                            text_field_icon(
                                ui,
                                &mut state.member.domain,
                                "mhs.unimal.ac.id",
                                None,
                                FIELD_HEIGHT,
                            );
                        },
                    );
                });
            });
            ui.add_space(16.0);

            two_columns(
                ui,
                |ui| {
                    field(ui, "No. WhatsApp", true, |ui| {
                        text_field_icon(
                            ui,
                            &mut state.member.whatsapp,
                            "08123456789",
                            Some(theme::icons::PHONE),
                            FIELD_HEIGHT,
                        );
                    });
                },
                |ui| {
                    field(ui, "Alamat", true, |ui| {
                        text_field_icon(
                            ui,
                            &mut state.member.address,
                            "Alamat lengkap",
                            Some(theme::icons::HOME),
                            FIELD_HEIGHT,
                        );
                    });
                },
            );
            ui.add_space(22.0);

            if action_button_icon(
                ui,
                theme::icons::QR_CODE,
                "Tampilkan QR",
                "Menyiapkan QR...",
                state.member.submitting,
                !offline,
            ) {
                action = ViewAction::Register;
            }
        });
    action
}

pub fn borrow_form(
    ui: &mut Ui,
    state: &mut AppState,
    offline: bool,
    loan_max_books: i64,
) -> ViewAction {
    let mut action = ViewAction::None;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
    ScrollArea::vertical()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(error) = state.borrow.error.as_ref() {
                status_banner(ui, Tone::Error, None, error);
                ui.add_space(16.0);
            }

            field(ui, "Identitas Anggota", true, |ui| {
                let response = text_field_icon(
                    ui,
                    &mut state.borrow.identifier,
                    "Contoh: 210170001 atau nama@unimal.ac.id",
                    Some(theme::icons::PERSON),
                    FIELD_HEIGHT,
                );
                if response.changed() {
                    state.borrow.idempotency.clear();
                }
            });
            ui.add_space(18.0);

            Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(16.0)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    Frame::new()
                        .inner_margin(Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                ui.label(RichText::new("Buku dipilih").font(theme::bold(14.0)));
                                ui.label(
                                    RichText::new(format!(
                                        "{} / {}",
                                        state.borrow.selected.len(),
                                        loan_max_books
                                    ))
                                    .size(12.5)
                                    .color(theme::MUTED),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if outlined_button(
                                        ui,
                                        Some(theme::icons::SEARCH),
                                        "Cari Buku",
                                        !offline
                                            && state.borrow.selected.len()
                                                < loan_max_books as usize,
                                        0.0,
                                        44.0,
                                    ) {
                                        action = ViewAction::PickBooks;
                                    }
                                });
                            });
                        });
                    ui.separator();
                    ui.add_space(12.0);

                    let mut remove_id = None;
                    if state.borrow.selected.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(34.0);
                            ui.label(
                                RichText::new("Belum ada buku dipilih.")
                                    .size(13.5)
                                    .color(theme::MUTED),
                            );
                            ui.add_space(34.0);
                        });
                    } else {
                        Frame::new()
                            .inner_margin(Margin::symmetric(12, 0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                for book in &state.borrow.selected {
                                    Frame::new()
                                        .fill(theme::SURFACE)
                                        .stroke(Stroke::new(1.0, theme::BORDER))
                                        .corner_radius(12.0)
                                        .inner_margin(Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                let width =
                                                    (ui.available_width() - 84.0).max(100.0);
                                                ui.allocate_ui_with_layout(
                                                    vec2(width, 40.0),
                                                    Layout::top_down(Align::LEFT),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(&book.title)
                                                                .font(theme::bold(14.0)),
                                                        );
                                                        ui.add_space(3.0);
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} | {}",
                                                                book.authors_label(),
                                                                book.identifier_label()
                                                            ))
                                                            .size(12.5)
                                                            .color(theme::MUTED),
                                                        );
                                                    },
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if secondary_button(ui, "Hapus", true, 74.0)
                                                        {
                                                            remove_id = Some(book.id);
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                    ui.add_space(8.0);
                                }
                            });
                    }
                    if let Some(id) = remove_id {
                        state.borrow.selected.retain(|item| item.id != id);
                        state.borrow.idempotency.clear();
                    }

                    ui.add_space(12.0);
                });

            ui.add_space(22.0);
            let complete =
                !state.borrow.identifier.trim().is_empty() && !state.borrow.selected.is_empty();
            if action_button_icon(
                ui,
                theme::icons::QR_SCANNER,
                "Lanjutkan Peminjaman",
                "Memproses...",
                state.borrow.submitting,
                complete && !offline,
            ) {
                action = ViewAction::Borrow;
            }
            if !complete {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Isi identitas anggota dan pilih minimal satu buku.")
                        .size(12.5)
                        .color(theme::SOFT),
                );
            }
        });
    action
}

pub fn return_form(
    ui: &mut Ui,
    state: &mut AppState,
    controller: &Controller,
    offline: bool,
) -> ViewAction {
    let mut action = ViewAction::None;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
    ScrollArea::vertical()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(error) = state.returning.error.as_ref() {
                status_banner(ui, Tone::Error, None, error);
                ui.add_space(16.0);
            }

            field(ui, "Identitas Anggota", true, |ui| {
                let identifier_before = state.returning.identifier.clone();
                text_field_icon(
                    ui,
                    &mut state.returning.identifier,
                    "Contoh: 210170001 atau nama@unimal.ac.id",
                    Some(theme::icons::PERSON),
                    FIELD_HEIGHT,
                );
                if state.returning.identifier != identifier_before {
                    state.returning.last_requested = String::new();
                    state.returning.changed_at = Some(Instant::now());
                }
            });
            ui.add_space(18.0);

            let debounce_done = state
                .returning
                .changed_at
                .is_some_and(|at| at.elapsed() >= Duration::from_millis(500));
            if debounce_done
                && state.returning.last_requested != state.returning.identifier
                && !state.returning.identifier.is_empty()
            {
                state.returning.last_requested = state.returning.identifier.clone();
                state.returning.changed_at = None;
                state.returning.search_generation =
                    state.returning.search_generation.wrapping_add(1);
                state.returning.loading_books = true;
                let identifier = state.returning.identifier.clone();
                controller.search_books(
                    SearchTarget::ReturnBooks(state.returning.search_generation),
                    String::new(),
                    "return".to_string(),
                    Some(identifier),
                );
            } else if debounce_done && state.returning.identifier.is_empty() {
                state.returning.borrowed.clear();
                state.returning.selected_ids.clear();
                state.returning.books_error = None;
                state.returning.loading_books = false;
            }
            if let Some(error) = state.returning.books_error.as_ref() {
                status_banner(
                    ui,
                    Tone::Error,
                    Some("Daftar pinjaman belum tersedia"),
                    error,
                );
                ui.add_space(14.0);
            }

            Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(16.0)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    Frame::new()
                        .inner_margin(Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Buku yang sedang dipinjam")
                                        .font(theme::bold(14.0)),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} dipilih",
                                            state.returning.selected_ids.len()
                                        ))
                                        .size(12.5)
                                        .color(theme::MUTED),
                                    );
                                });
                            });
                        });
                    ui.separator();
                    ui.add_space(12.0);

                    if state.returning.identifier.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.label(
                                RichText::new(
                                    "Masukkan identitas anggota untuk melihat daftar pinjaman aktif.",
                                )
                                .size(13.5)
                                .color(theme::MUTED),
                            );
                            ui.add_space(20.0);
                        });
                    } else if state.returning.loading_books {
                        ui.vertical_centered(|ui| {
                            ui.add_space(24.0);
                            ui.add(egui::Spinner::new().size(22.0).color(theme::PRIMARY));
                            ui.add_space(24.0);
                        });
                    } else if state.returning.borrowed.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.label(
                                RichText::new("Tidak ada pinjaman aktif untuk identitas ini.")
                                    .size(13.5)
                                    .color(theme::MUTED),
                            );
                            ui.add_space(20.0);
                        });
                    } else {
                        for book in &state.returning.borrowed {
                            let selected = state.returning.selected_ids.contains(&book.id);
                            if book_select_row(ui, book, selected) {
                                if selected {
                                    state.returning.selected_ids.remove(&book.id);
                                } else {
                                    state.returning.selected_ids.insert(book.id);
                                }
                                state.returning.idempotency.clear();
                            }
                            ui.add_space(8.0);
                        }
                    }
                    ui.add_space(4.0);
                });

            ui.add_space(22.0);
            let count = state.returning.selected_ids.len();
            if action_button_icon(
                ui,
                theme::icons::ASSIGNMENT_RETURN,
                &format!("Kembalikan {count} Buku"),
                "Memproses...",
                state.returning.submitting,
                count > 0 && !offline,
            ) {
                action = ViewAction::Return;
            }
        });
    action
}

fn book_select_row(ui: &mut Ui, book: &crate::models::KioskBook, selected: bool) -> bool {
    let fill = if selected {
        theme::PRIMARY.gamma_multiply(0.06)
    } else {
        theme::SURFACE
    };
    let stroke = Stroke::new(
        1.0,
        if selected {
            theme::PRIMARY
        } else {
            theme::BORDER
        },
    );
    let response = Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(12.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(5),
                    Stroke::new(
                        1.5,
                        if selected {
                            theme::PRIMARY
                        } else {
                            theme::BORDER
                        },
                    ),
                    StrokeKind::Inside,
                );
                if selected {
                    ui.painter().rect_filled(
                        rect.shrink(4.0),
                        CornerRadius::same(3),
                        theme::PRIMARY,
                    );
                }
                ui.add_space(12.0);
                let width = ui.available_width();
                ui.allocate_ui_with_layout(
                    vec2(width, 42.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(RichText::new(&book.title).font(theme::bold(14.0)));
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                book.authors_label(),
                                book.identifier_label()
                            ))
                            .size(12.5)
                            .color(theme::MUTED),
                        );
                    },
                );
            });
        })
        .response
        .interact(Sense::click());
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn close_button(ui: &mut Ui) -> bool {
    text_icon_button(ui, theme::icons::CLOSE, "Tutup", theme::PRIMARY)
}

pub fn validate_visit(state: &mut AppState) -> bool {
    let mut errors = Vec::new();
    if state.visit.name.trim().is_empty() {
        errors.push("Nama wajib diisi.".to_string());
    }
    if state.visit.visitor_type.is_none() {
        errors.push("Pilih jenis pengunjung.".to_string());
    }
    if state.visit.purpose.is_none() {
        errors.push("Pilih tujuan kunjungan.".to_string());
    }
    let requires_identity = state
        .visit
        .visitor_type
        .as_deref()
        .is_some_and(|value| value != "umum");
    if requires_identity {
        let identity = state.visit.identity.trim();
        if !identity.is_empty()
            && !(identity.len() >= 6
                && identity.len() <= 30
                && identity.chars().all(|c| c.is_ascii_digit()))
        {
            errors.push("Nomor identitas 6–30 digit angka.".to_string());
        }
    }
    let notes = state.visit.notes.trim();
    if !notes.is_empty() && notes.chars().count() < 10 {
        errors.push("Catatan minimal 10 karakter.".to_string());
    }
    state.visit.field_errors = errors;
    state.visit.error = state.visit.field_errors.first().cloned();
    state.visit.field_errors.is_empty()
}

pub fn compose_member_email(state: &AppState) -> String {
    let local = state
        .member
        .local_part
        .trim()
        .trim_matches('@')
        .to_lowercase();
    let domain = state
        .member
        .domain
        .trim()
        .to_lowercase()
        .trim_start_matches('@')
        .to_string();
    if local.is_empty() && domain.is_empty() {
        String::new()
    } else {
        format!("{local}@{domain}")
    }
}

pub fn validate_member(state: &mut AppState) -> bool {
    let mut errors = Vec::new();
    if state.member.name.trim().is_empty() {
        errors.push("Nama wajib diisi.".to_string());
    }
    let local = state.member.local_part.trim().trim_matches('@');
    let domain = state
        .member
        .domain
        .trim()
        .to_lowercase()
        .trim_start_matches('@')
        .to_string();
    if local.is_empty() && domain.is_empty() {
        errors.push("Email wajib diisi.".to_string());
    } else if local.is_empty() {
        errors.push("Masukkan bagian email sebelum tanda @.".to_string());
    } else if !ALLOWED_DOMAINS.contains(&domain.as_str()) {
        errors.push(
            "Gunakan email UNIMAL dengan domain @mhs.unimal.ac.id atau @unimal.ac.id.".to_string(),
        );
    }
    if state.member.whatsapp.trim().is_empty() {
        errors.push("Nomor WhatsApp wajib diisi.".to_string());
    } else if !is_valid_whatsapp(&state.member.whatsapp) {
        errors.push("Nomor WhatsApp tidak valid.".to_string());
    }
    if state.member.address.trim().is_empty() {
        errors.push("Alamat wajib diisi.".to_string());
    }
    state.member.field_errors = errors;
    state.member.error = state.member.field_errors.first().cloned();
    state.member.field_errors.is_empty()
}

pub fn open_book_picker(state: &mut AppState) {
    let selected: std::collections::HashSet<i64> =
        state.borrow.selected.iter().map(|book| book.id).collect();
    state.dialog = Some(DialogState::BookPicker {
        query: String::new(),
        results: Vec::new(),
        selected,
        loading: false,
        error: None,
        generation: 0,
        last_requested: String::new(),
        changed_at: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatsapp_validation_matches_server_rule() {
        assert!(is_valid_whatsapp("08123456789"));
        assert!(is_valid_whatsapp("628123456789"));
        assert!(is_valid_whatsapp("8123456789"));
        assert!(!is_valid_whatsapp("081"));
        assert!(!is_valid_whatsapp("07123456789"));
        assert!(!is_valid_whatsapp("081234567890123456789"));
    }

    #[test]
    fn member_email_composition_and_domain_rules() {
        let mut state = AppState::new();
        state.member.name = "Siti Aminah".to_string();
        state.member.whatsapp = "08123456789".to_string();
        state.member.address = "Lhokseumawe".to_string();
        state.member.local_part = "Siti@".to_string();
        state.member.domain = " MHS.UNIMAL.AC.ID ".to_string();
        assert_eq!(compose_member_email(&state), "siti@mhs.unimal.ac.id");
        assert!(validate_member(&mut state));

        state.member.domain = "gmail.com".to_string();
        assert!(!validate_member(&mut state));
        assert!(
            state
                .member
                .error
                .as_deref()
                .is_some_and(|message| message.contains("UNIMAL"))
        );
    }

    #[test]
    fn idempotency_basis_includes_sorted_book_ids() {
        let mut state = AppState::new();
        state.borrow.identifier = "210170001".to_string();
        state.borrow.selected = vec![
            crate::models::KioskBook::from_json(&serde_json::json!({"id": 43})),
            crate::models::KioskBook::from_json(&serde_json::json!({"id": 42})),
        ];
        assert_eq!(borrow_idempotency_basis(&state), "borrow|210170001|42,43");
    }
}

pub fn borrow_idempotency_basis(state: &AppState) -> String {
    let mut ids: Vec<i64> = state.borrow.selected.iter().map(|book| book.id).collect();
    ids.sort_unstable();
    let ids_text = ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    format!("borrow|{}|{ids_text}", state.borrow.identifier.trim())
}

pub fn return_idempotency_basis(state: &AppState) -> String {
    let mut ids: Vec<i64> = state.returning.selected_ids.iter().copied().collect();
    ids.sort_unstable();
    let ids_text = ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    format!("return|{}|{ids_text}", state.returning.identifier.trim())
}
