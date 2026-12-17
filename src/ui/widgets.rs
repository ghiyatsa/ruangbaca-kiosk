//! Widget bersama: kartu, banner, tombol, field, toast, dan logo.

use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Margin, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, pos2, vec2,
};

use super::theme;
use crate::state::{Toast, Tone};

pub fn card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(20.0)
        .inner_margin(Margin::same(20))
        .show(ui, add_contents);
}

pub fn soft_panel(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(theme::SOFT_PANEL)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(14.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            // Frame mewarisi layout induk; paksa susunan atas-bawah agar isi
            // tidak terbalik saat panel ini dipasang dengan Layout::bottom_up.
            ui.with_layout(egui::Layout::top_down(Align::LEFT), add_contents);
        });
}

fn tone_colors(tone: Tone) -> (Color32, Color32, Color32) {
    match tone {
        Tone::Success => (
            Color32::from_rgb(0xEC, 0xFD, 0xF5),
            Color32::from_rgb(0xA7, 0xF3, 0xD0),
            theme::SUCCESS,
        ),
        Tone::Info => (
            Color32::from_rgb(0xEF, 0xF6, 0xFF),
            Color32::from_rgb(0xBF, 0xDB, 0xFE),
            Color32::from_rgb(0x1D, 0x4E, 0xD8),
        ),
        Tone::Warning => (
            Color32::from_rgb(0xFF, 0xFB, 0xEB),
            Color32::from_rgb(0xFD, 0xE6, 0x8A),
            theme::WARNING,
        ),
        Tone::Error => (
            Color32::from_rgb(0xFE, 0xF2, 0xF2),
            Color32::from_rgb(0xFE, 0xCA, 0xCA),
            theme::DANGER,
        ),
    }
}

fn tone_icon(tone: Tone) -> char {
    match tone {
        Tone::Success => theme::icons::CHECK_CIRCLE,
        Tone::Info => theme::icons::INFO,
        Tone::Warning => theme::icons::WARNING,
        Tone::Error => theme::icons::ERROR,
    }
}

pub fn status_banner(ui: &mut Ui, tone: Tone, title: Option<&str>, message: &str) {
    let (background, border, accent) = tone_colors(tone);
    Frame::new()
        .fill(background)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(14.0)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(theme::icon(tone_icon(tone), 20.0, accent));
                ui.add_space(12.0);
                let width = ui.available_width();
                ui.allocate_ui_with_layout(
                    vec2(width, 0.0),
                    egui::Layout::top_down(Align::LEFT),
                    |ui| {
                        if let Some(title) = title {
                            ui.label(RichText::new(title).font(theme::bold(14.0)).color(accent));
                            ui.add_space(2.0);
                        }
                        ui.label(
                            RichText::new(message)
                                .size(13.5)
                                .color(Color32::from_rgb(0x37, 0x41, 0x51)),
                        );
                    },
                );
            });
        });
}

pub fn offline_banner(ui: &mut Ui) {
    Frame::new()
        .fill(Color32::from_rgb(0xFF, 0xFB, 0xEB))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0xFD, 0xE6, 0x8A)))
        .corner_radius(14.0)
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(theme::icon(theme::icons::WIFI_OFF, 22.0, theme::WARNING));
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Koneksi ke server terputus")
                            .font(theme::bold(14.0))
                            .color(theme::WARNING),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "Layanan sementara tidak dapat digunakan. Kiosk akan aktif \
                             kembali sendiri begitu jaringan pulih.",
                        )
                        .size(13.0)
                        .color(theme::MUTED),
                    );
                });
            });
        });
}

pub fn field_label(ui: &mut Ui, label: &str, required: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(RichText::new(label).font(theme::semibold(13.0)));
        if required {
            ui.label(RichText::new(" *").size(13.0).color(theme::DANGER));
        }
    });
}

pub const FIELD_HEIGHT: f32 = 56.0;

/// Bingkai field digambar manual agar tingginya pasti seperti
/// `InputDecoration` Flutter: latar lebih dulu, isi field, lalu garis tepi.
fn field_outline(ui: &Ui, rect: egui::Rect, focused: bool) {
    let (color, width) = if focused {
        (theme::PRIMARY, 1.6)
    } else {
        (theme::BORDER, 1.0)
    };
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
}

/// Kolom teks dengan bingkai membulat seperti `InputDecoration` Flutter.
pub fn text_field(ui: &mut Ui, text: &mut String, hint: &str, height: f32) -> Response {
    text_field_icon(ui, text, hint, None, height)
}

pub fn text_field_icon(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    glyph: Option<char>,
    height: f32,
) -> Response {
    text_field_suffix(ui, text, hint, glyph, None, height).0
}

/// Kolom teks dengan ikon kiri dan tombol ikon kanan, meniru `TextField`
/// Flutter ber-`prefixIcon` + `suffixIcon`. Mengembalikan respons isian dan
/// penanda apakah tombol kanan diklik.
pub fn text_field_suffix(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    glyph: Option<char>,
    suffix: Option<char>,
    height: f32,
) -> (Response, bool) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(14), theme::SURFACE);

    let mut left = rect.left() + 18.0;
    if let Some(glyph) = glyph {
        let galley =
            ui.painter()
                .layout_no_wrap(glyph.to_string(), theme::icon_font(20.0), theme::MUTED);
        let icon_width = galley.size().x;
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter().galley(pos2(left, y), galley, theme::MUTED);
        left += icon_width + 8.0;
    }

    let mut right = rect.right() - 18.0;
    let mut suffix_clicked = false;
    if let Some(glyph) = suffix {
        let button = egui::Rect::from_center_size(
            pos2(rect.right() - 24.0, rect.center().y),
            vec2(40.0, 40.0),
        );
        let response = ui.interact(button, ui.id().with("field-suffix"), Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(button, CornerRadius::same(20), theme::SOFT_PANEL);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().text(
            button.center(),
            Align2::CENTER_CENTER,
            glyph.to_string(),
            theme::icon_font(20.0),
            theme::PRIMARY,
        );
        suffix_clicked = response.clicked();
        right = button.left() - 8.0;
    }

    let text_rect = egui::Rect::from_min_max(
        pos2(left, rect.top()),
        pos2(right.max(left + 10.0), rect.bottom()),
    );
    let response = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(text_rect)
                .layout(egui::Layout::left_to_right(Align::Center)),
            |ui| {
                ui.set_clip_rect(text_rect);
                ui.add_sized(
                    [text_rect.width(), height],
                    egui::TextEdit::singleline(text)
                        .font(egui::FontId::proportional(16.0))
                        .hint_text(hint)
                        .frame(Frame::new().fill(Color32::TRANSPARENT))
                        .vertical_align(Align::Center),
                )
            },
        )
        .inner;

    field_outline(ui, rect, response.has_focus());
    (response, suffix_clicked)
}

pub fn multiline_field(ui: &mut Ui, text: &mut String, hint: &str, height: f32) -> Response {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height + 20.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(14), theme::SURFACE);

    let text_rect = rect.shrink2(vec2(18.0, 10.0));
    let response = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(text_rect)
                .layout(egui::Layout::top_down(Align::LEFT)),
            |ui| {
                ui.set_clip_rect(text_rect);
                ui.add_sized(
                    [text_rect.width(), height],
                    egui::TextEdit::multiline(text)
                        .font(egui::FontId::proportional(16.0))
                        .hint_text(hint)
                        .frame(Frame::new()),
                )
            },
        )
        .inner;

    field_outline(ui, rect, response.has_focus());
    response
}

/// Tombol utama selebar panel, setara `FilledButton` Flutter.
pub fn primary_button(ui: &mut Ui, label: &str, enabled: bool, height: f32) -> bool {
    filled_button(ui, None, label, enabled, height)
}

pub fn filled_button(
    ui: &mut Ui,
    glyph: Option<char>,
    label: &str,
    enabled: bool,
    height: f32,
) -> bool {
    let width = ui.available_width().max(120.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);

    let fill = if !enabled {
        theme::PRIMARY.gamma_multiply(0.42)
    } else if response.hovered() {
        theme::PRIMARY_DARK
    } else {
        theme::PRIMARY
    };
    ui.painter().rect_filled(rect, CornerRadius::same(14), fill);

    let font = theme::semibold(17.0);
    let text_color = Color32::from_white_alpha(255);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, text_color);
    let icon_galley = glyph.map(|glyph| {
        ui.painter()
            .layout_no_wrap(glyph.to_string(), theme::icon_font(20.0), text_color)
    });
    let gap = if icon_galley.is_some() { 8.0 } else { 0.0 };
    let icon_width = icon_galley
        .as_ref()
        .map(|galley| galley.size().x)
        .unwrap_or(0.0);
    let total_width = icon_width + gap + galley.size().x;
    let mut x = rect.center().x - total_width / 2.0;

    if let Some(icon_galley) = icon_galley {
        let y = rect.center().y - icon_galley.size().y / 2.0;
        ui.painter().galley(pos2(x, y), icon_galley, text_color);
        x += icon_width + gap;
    }
    let y = rect.center().y - galley.size().y / 2.0;
    ui.painter().galley(pos2(x, y), galley, text_color);

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

/// Tombol teks dengan ikon Material, setara `TextButton.icon` Flutter.
pub fn text_icon_button(ui: &mut Ui, glyph: char, label: &str, color: Color32) -> bool {
    let icon_galley = ui
        .painter()
        .layout_no_wrap(glyph.to_string(), theme::icon_font(18.0), color);
    let text_galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::semibold(14.0), color);
    let content_width = icon_galley.size().x + 8.0 + text_galley.size().x;
    let width = content_width + 20.0;
    let icon_width = icon_galley.size().x;
    let height = 40.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(10), color.gamma_multiply(0.08));
    }
    let start_x = rect.center().x - content_width / 2.0;
    let icon_y = rect.center().y - icon_galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(start_x, icon_y), icon_galley, color);
    let text_y = rect.center().y - text_galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(start_x + icon_width + 8.0, text_y), text_galley, color);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn secondary_button(ui: &mut Ui, label: &str, enabled: bool, width: f32) -> bool {
    outlined_button(ui, None, label, enabled, width, 44.0)
}

/// `OutlinedButton` Flutter: putih, garis `BORDER`, radius 14.
pub fn outlined_button(
    ui: &mut Ui,
    glyph: Option<char>,
    label: &str,
    enabled: bool,
    width: f32,
    height: f32,
) -> bool {
    let text_color = if enabled { theme::TEXT } else { theme::SOFT };
    let icon_galley = glyph.map(|glyph| {
        ui.painter()
            .layout_no_wrap(glyph.to_string(), theme::icon_font(18.0), text_color)
    });
    let text_galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), theme::semibold(15.0), text_color);
    let gap = if icon_galley.is_some() { 8.0 } else { 0.0 };
    let icon_width = icon_galley
        .as_ref()
        .map(|galley| galley.size().x)
        .unwrap_or(0.0);
    let content_width = icon_width + gap + text_galley.size().x;
    let button_width = width.max(content_width + 32.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(button_width, height), sense);

    ui.painter().rect_filled(
        rect,
        CornerRadius::same(14),
        if enabled && response.hovered() {
            theme::SOFT_PANEL
        } else {
            theme::SURFACE
        },
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );

    let mut x = rect.center().x - content_width / 2.0;
    if let Some(icon_galley) = icon_galley {
        let y = rect.center().y - icon_galley.size().y / 2.0;
        ui.painter().galley(pos2(x, y), icon_galley, text_color);
        x += icon_width + gap;
    }
    let y = rect.center().y - text_galley.size().y / 2.0;
    ui.painter().galley(pos2(x, y), text_galley, text_color);

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

/// Tombol utama dengan indikator "Menyimpan..." saat transaksi berjalan.
pub fn action_button(
    ui: &mut Ui,
    idle_label: &str,
    busy_label: &str,
    busy: bool,
    enabled: bool,
) -> bool {
    let label = if busy { busy_label } else { idle_label };
    filled_button(ui, None, label, enabled && !busy, 58.0)
}

pub fn action_button_icon(
    ui: &mut Ui,
    glyph: char,
    idle_label: &str,
    busy_label: &str,
    busy: bool,
    enabled: bool,
) -> bool {
    let label = if busy { busy_label } else { idle_label };
    filled_button(ui, Some(glyph), label, enabled && !busy, 58.0)
}

pub fn toast(ctx: &egui::Context, toast: &Toast) {
    let (background, border, accent) = tone_colors(toast.tone);
    egui::Area::new(egui::Id::new("kiosk-toast"))
        .anchor(Align2::CENTER_TOP, vec2(0.0, 20.0))
        .interactable(false)
        .show(ctx, |ui| {
            Frame::new()
                .fill(background)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(16.0)
                .inner_margin(Margin::symmetric(18, 15))
                .shadow(egui::Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_black_alpha(40),
                })
                .show(ui, |ui| {
                    ui.set_max_width(520.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(theme::icon(tone_icon(toast.tone), 22.0, accent));
                        ui.add_space(12.0);
                        let width = ui.available_width().min(460.0);
                        ui.allocate_ui_with_layout(
                            vec2(width, 0.0),
                            egui::Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.label(
                                    RichText::new(&toast.title)
                                        .font(theme::bold(15.5))
                                        .color(accent),
                                );
                                if !toast.message.is_empty() {
                                    ui.label(
                                        RichText::new(&toast.message).size(13.5).color(theme::TEXT),
                                    );
                                }
                                if !toast.detail.is_empty() {
                                    ui.label(
                                        RichText::new(&toast.detail)
                                            .font(theme::bold(13.0))
                                            .color(theme::TEXT),
                                    );
                                }
                            },
                        );
                    });
                });
        });
}

/// Kotak ikon dengan latar lembut, dipakai menu dan judul panel.
pub fn icon_tile(ui: &mut Ui, glyph: char, size: f32, tile: f32, filled: bool) {
    icon_tile_alpha(ui, glyph, size, tile, filled, 0.12);
}

pub fn icon_tile_alpha(ui: &mut Ui, glyph: char, size: f32, tile: f32, filled: bool, alpha: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(tile, tile), Sense::hover());
    let background = if filled {
        theme::PRIMARY.gamma_multiply(alpha)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), background);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph.to_string(),
        theme::icon_font(size),
        theme::PRIMARY,
    );
}

pub fn icon_label(ui: &mut Ui, glyph: char, size: f32, color: Color32) {
    ui.label(theme::icon(glyph, size, color));
}

/// Sakelar Material (`Switch`) berukuran 52x32 dengan knop bulat.
pub fn switch(ui: &mut Ui, on: &mut bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(52.0, 32.0), Sense::click());
    let changed = response.clicked();
    if changed {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let track = if *on { theme::PRIMARY } else { theme::BORDER };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(16), track);
    let knob_x = egui::lerp((rect.left() + 16.0)..=(rect.right() - 16.0), t);
    let knob = pos2(knob_x, rect.center().y);
    ui.painter()
        .circle_filled(knob + vec2(0.0, 1.0), 11.0, Color32::from_black_alpha(28));
    ui.painter().circle_filled(knob, 11.0, Color32::WHITE);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    changed
}

/// Cangkang dialog Material seperti `Dialog` Flutter: kartu putih radius 22,
/// padding 24, judul berikon, dan tombol tutup bulat.
///
/// `tiled` meniru `MemberKeyDialog` Flutter (ikon dalam kotak 42x42); bila
/// `false` ikon digambar polos seperti dialog pemilih buku.
///
/// Mengembalikan hasil isi dialog beserta penanda apakah dialog ditutup lewat
/// tombol silang, tombol Esc, atau klik di luar kartu.
pub fn dialog_shell<T>(
    ctx: &egui::Context,
    id: &str,
    glyph: char,
    title: &str,
    width: f32,
    tiled: bool,
    add_contents: impl FnOnce(&mut Ui) -> T,
) -> (T, bool) {
    let mut dismissed = false;
    let modal = egui::Modal::new(egui::Id::new(id))
        .frame(
            Frame::new()
                .fill(theme::SURFACE)
                .corner_radius(22.0)
                .inner_margin(Margin::same(24))
                .shadow(egui::Shadow {
                    offset: [0, 12],
                    blur: 32,
                    spread: 0,
                    color: Color32::from_black_alpha(60),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (icon_size, gap) = if tiled {
                    icon_tile(ui, glyph, 22.0, 42.0, true);
                    (42.0, 12.0)
                } else {
                    let galley = ui.painter().layout_no_wrap(
                        glyph.to_string(),
                        theme::icon_font(24.0),
                        theme::PRIMARY,
                    );
                    let size = galley.size();
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    ui.painter().galley(rect.min, galley, theme::PRIMARY);
                    (size.x, 10.0)
                };
                ui.add_space(gap);
                let title_width = (ui.available_width() - 40.0 - 8.0).max(80.0);
                ui.allocate_ui_with_layout(
                    vec2(title_width, icon_size.max(42.0)),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(RichText::new(title).font(theme::bold(18.0)));
                    },
                );
                ui.add_space(8.0);
                if close_button(ui) {
                    dismissed = true;
                }
            });
            ui.add_space(12.0);
            add_contents(ui)
        });
    if modal.should_close() {
        dismissed = true;
    }
    (modal.inner, dismissed)
}

/// Tombol ikon bulat 40x40 berisi ikon `close`, setara `IconButton` Flutter.
pub fn close_button(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(20),
            theme::TEXT.gamma_multiply(0.06),
        );
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        theme::icons::CLOSE.to_string(),
        theme::icon_font(22.0),
        theme::MUTED,
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Logo Ruang Baca, digambar ulang dari `assets/ruangbaca-logo.svg`.
pub fn logo(ui: &mut Ui, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let scale = size / 3400.0;
    let point = |x: f32, y: f32| rect.min + vec2(x * scale, y * scale);
    let line = |ui: &Ui, from: (f32, f32), to: (f32, f32), width: f32, color: Color32| {
        ui.painter().line_segment(
            [point(from.0, from.1), point(to.0, to.1)],
            Stroke::new(width * scale, color),
        );
    };

    let color = theme::PRIMARY;
    line(ui, (1063.0, 719.0), (2336.0, 719.0), 291.0, color);
    line(ui, (1063.0, 2681.0), (2336.0, 2681.0), 291.0, color);
    line(ui, (732.0, 1063.0), (732.0, 2336.0), 291.0, color);
    line(ui, (2668.0, 1063.0), (2668.0, 2336.0), 291.0, color);
    line(ui, (1148.0, 2220.0), (1708.0, 1700.0), 180.0, color);
    line(ui, (1708.0, 1700.0), (1148.0, 1180.0), 180.0, color);
    line(ui, (1765.0, 2220.0), (2262.0, 2220.0), 167.0, color);
    for (index, x) in [1960.0, 2086.0, 2211.0, 2336.0].iter().enumerate() {
        let alpha = [200, 130, 80, 55][index];
        line(
            ui,
            (*x, 1179.0),
            (*x, 1522.0),
            96.0,
            Color32::from_rgba_unmultiplied(
                theme::PRIMARY.r(),
                theme::PRIMARY.g(),
                theme::PRIMARY.b(),
                alpha,
            ),
        );
    }

    response
}
