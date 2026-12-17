//! Palet, font, dan tema kiosk yang diselaraskan dengan aplikasi Flutter.
//!
//! Flutter memakai Segoe UI (font sistem Windows) untuk seluruh teks dan
//! Material Icons untuk ikon. egui tidak memuat keduanya secara bawaan, jadi
//! di sini Segoe UI dibaca dari folder font Windows dan Material Icons
//! disertakan bersama binary.

use std::sync::Arc;

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
    TextStyle, Visuals,
};

pub const PRIMARY: Color32 = Color32::from_rgb(0x43, 0x38, 0xCA);
pub const PRIMARY_DARK: Color32 = Color32::from_rgb(0x37, 0x30, 0xA3);
pub const SURFACE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const BACKGROUND: Color32 = Color32::from_rgb(0xF4, 0xF5, 0xFB);
pub const BORDER: Color32 = Color32::from_rgb(0xE2, 0xE4, 0xEE);
pub const SUCCESS: Color32 = Color32::from_rgb(0x15, 0x80, 0x3D);
pub const WARNING: Color32 = Color32::from_rgb(0xB4, 0x53, 0x09);
pub const DANGER: Color32 = Color32::from_rgb(0xB9, 0x1C, 0x1C);
pub const TEXT: Color32 = Color32::from_rgb(0x1E, 0x22, 0x33);
pub const MUTED: Color32 = Color32::from_rgb(0x6B, 0x72, 0x80);
pub const SOFT: Color32 = Color32::from_rgb(0x9C, 0xA3, 0xAF);
pub const SOFT_PANEL: Color32 = Color32::from_rgb(0xF8, 0xF9, 0xFC);

pub const PROGRAM_NAME: &str = "Program Studi Teknik Informatika";
pub const UNIVERSITY_NAME: &str = "Universitas Malikussaleh";
pub const BRAND_NAME: &str = "Ruang Baca Teknik Informatika";
pub const BRAND_AFFILIATION: &str = "Program Studi Teknik Informatika Universitas Malikussaleh";

/// Glyph Material Icons yang dipakai UI, memakai codepoint Flutter agar
/// ikon outline tampil sama persis dengan aplikasi lama.
pub mod icons {
    pub const ASSIGNMENT: char = '\u{ee98}';
    pub const PERSON_ADD: char = '\u{f275}';
    pub const BOOK: char = '\u{eedf}';
    pub const ASSIGNMENT_RETURN: char = '\u{ee99}';
    pub const GROUPS: char = '\u{f0db}';
    pub const CHEVRON_RIGHT: char = '\u{e15f}';
    pub const ARROW_DROP_DOWN: char = '\u{e098}';
    pub const CLOSE: char = '\u{e16a}';
    pub const SAVE: char = '\u{f334}';
    pub const PERSON: char = '\u{e497}';
    pub const BADGE: char = '\u{eeb8}';
    pub const APARTMENT: char = '\u{ee7a}';
    pub const HOME: char = '\u{f107}';
    pub const ALTERNATE_EMAIL: char = '\u{e081}';
    pub const WIFI_OFF: char = '\u{f02bd}';
    pub const CLOUD_OFF: char = '\u{ef61}';
    pub const REFRESH: char = '\u{e514}';
    pub const PHONE: char = '\u{f290}';
    pub const QR_SCANNER: char = '\u{e4f7}';
    pub const QR_CODE: char = '\u{e4f6}';
    pub const LOCK_OPEN: char = '\u{e3b0}';
    pub const LOCK_CLOCK: char = '\u{e3af}';
    pub const CHECK_CIRCLE: char = '\u{e15a}';
    pub const CHECK: char = '\u{e156}';
    pub const ERROR: char = '\u{e238}';
    pub const WARNING: char = '\u{f4ae}';
    pub const INFO: char = '\u{e33d}';
    pub const SEARCH: char = '\u{e567}';
    pub const ARROW_FORWARD: char = '\u{e09b}';
    pub const MENU_BOOK: char = '\u{f1c2}';
    pub const CLOSE_SMALL: char = '\u{e16a}';
}

/// Font semibold (Segoe UI Semibold) untuk teks w600 seperti Flutter.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// Font bold (Segoe UI Bold) untuk judul w700 seperti Flutter.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

pub fn icon(glyph: char, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(glyph.to_string())
        .font(icon_font(size))
        .color(color)
}

fn load_windows_font(name: &str) -> Option<Vec<u8>> {
    let root = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
    std::fs::read(root.join("Fonts").join(name)).ok()
}

fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    if let Some(bytes) = load_windows_font("segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe-ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    if let Some(bytes) = load_windows_font("seguisb.ttf") {
        fonts.font_data.insert(
            "segoe-ui-semibold".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }
    if let Some(bytes) = load_windows_font("segoeuib.ttf") {
        fonts.font_data.insert(
            "segoe-ui-bold".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }

    fonts.font_data.insert(
        "material-icons".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/MaterialIcons-Regular.otf"
        ))),
    );

    if fonts.font_data.contains_key("segoe-ui") {
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .expect("proportional family")
            .insert(0, "segoe-ui".to_owned());
    }

    let mut semibold_family = Vec::new();
    if fonts.font_data.contains_key("segoe-ui-semibold") {
        semibold_family.push("segoe-ui-semibold".to_owned());
    }
    if fonts.font_data.contains_key("segoe-ui") {
        semibold_family.push("segoe-ui".to_owned());
    }
    if !semibold_family.is_empty() {
        fonts
            .families
            .insert(FontFamily::Name("semibold".into()), semibold_family);
    }

    let mut bold_family = Vec::new();
    if fonts.font_data.contains_key("segoe-ui-bold") {
        bold_family.push("segoe-ui-bold".to_owned());
    }
    if fonts.font_data.contains_key("segoe-ui-semibold") {
        bold_family.push("segoe-ui-semibold".to_owned());
    }
    if !bold_family.is_empty() {
        fonts
            .families
            .insert(FontFamily::Name("bold".into()), bold_family);
    }

    fonts.families.insert(
        FontFamily::Name("icons".into()),
        vec!["material-icons".to_owned()],
    );

    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &Context) {
    install_fonts(ctx);

    let mut visuals = Visuals::light();
    visuals.window_fill = BACKGROUND;
    visuals.panel_fill = BACKGROUND;
    visuals.faint_bg_color = BACKGROUND;
    visuals.extreme_bg_color = SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = PRIMARY.gamma_multiply(0.22);
    visuals.selection.stroke = Stroke::new(1.5, PRIMARY);

    visuals.widgets.noninteractive.bg_fill = BACKGROUND;
    visuals.widgets.noninteractive.fg_stroke.color = TEXT;
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.fg_stroke.color = TEXT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_fill = SOFT_PANEL;
    visuals.widgets.hovered.fg_stroke.color = TEXT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, PRIMARY);
    visuals.widgets.active.bg_fill = PRIMARY.gamma_multiply(0.08);
    visuals.widgets.active.fg_stroke.color = TEXT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, PRIMARY);

    for widgets in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widgets.corner_radius = CornerRadius::same(10);
    }

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(16.0, 12.0);
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(12.5));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(28.0));
    ctx.set_style_of(egui::Theme::Light, style);
}
