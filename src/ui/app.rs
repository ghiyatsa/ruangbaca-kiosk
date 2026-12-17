//! Akar aplikasi eframe: pompa pesan, pintasan, idle, dialog, dan render.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use chrono::Local;
use egui::{
    Align, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, pos2, vec2,
};

use super::dialogs::{self, DialogAction};
use super::theme;
use super::views::{self, ViewAction};
use super::widgets::{action_button_icon, icon_tile, offline_banner, toast};
use crate::api::ApiError;
use crate::controller::Controller;
use crate::models::{KioskBookSearchResult, MemberClaim};
use crate::platform;
use crate::state::{
    AppState, ConnectionState, DialogState, Menu, ScanFlow, SearchTarget, Status, Toast, UiMsg,
};

pub struct KioskApp {
    pub controller: Controller,
    rx: Receiver<UiMsg>,
    state: AppState,
    watch_started: bool,
}

impl KioskApp {
    pub fn new(controller: Controller, rx: Receiver<UiMsg>) -> Self {
        Self {
            controller,
            rx,
            state: AppState::new(),
            watch_started: false,
        }
    }

    fn apply_message(&mut self, message: UiMsg) {
        match message {
            UiMsg::InitialBootstrap(Ok(data)) => {
                self.state.bootstrap = Some(data);
                self.state.status = Status::Ready;
                if !self.watch_started {
                    self.controller.start_connection_watch();
                    self.watch_started = true;
                }
            }
            UiMsg::InitialBootstrap(Err(error)) => {
                self.state.status = Status::Error;
                self.state.startup_error = Some(error.best_message());
            }
            UiMsg::RefreshBootstrap(Ok(data)) => self.state.bootstrap = Some(data),
            UiMsg::RefreshBootstrap(Err(_)) => {}
            UiMsg::ConnectionCheck(Ok(data)) => {
                self.state.bootstrap = Some(data);
                self.state.connection = ConnectionState::Online;
            }
            UiMsg::ConnectionCheck(Err(error)) => {
                self.state.connection = if error.is_connection_error {
                    ConnectionState::Offline
                } else {
                    ConnectionState::Online
                };
            }
            UiMsg::Visit(Ok(result)) => {
                self.state.visit.submitting = false;
                let name = if result.name.is_empty() {
                    "Anda".to_string()
                } else {
                    result.name.clone()
                };
                let time = result
                    .visited_at
                    .map(|date| date.format("%H:%M").to_string())
                    .unwrap_or_else(|| "-".to_string());
                self.state.visit = Default::default();
                self.state.toast = Some(Toast::new(
                    "Kunjungan Tercatat",
                    format!("Terima kasih, {name}. Kehadiran Anda telah dicatat."),
                    format!("Waktu: {time}"),
                ));
                self.controller.refresh_quietly();
            }
            UiMsg::Visit(Err(error)) => {
                self.state.visit.submitting = false;
                self.state.visit.error = Some(error.best_message());
            }
            UiMsg::MemberVisit(Ok(result)) => {
                self.state.visit.submitting = false;
                self.state.pending_scan = None;
                let name = if result.name.is_empty() {
                    "Anda".to_string()
                } else {
                    result.name.clone()
                };
                let time = result
                    .visited_at
                    .map(|date| date.format("%H:%M").to_string())
                    .unwrap_or_else(|| "-".to_string());
                self.state.toast = Some(Toast::new(
                    "Kunjungan Tercatat",
                    format!("Terima kasih, {name}. Kehadiran Anda telah dicatat."),
                    format!("Waktu: {time}"),
                ));
                self.controller.refresh_quietly();
            }
            UiMsg::MemberVisit(Err(error)) => {
                self.state.visit.submitting = false;
                self.state.pending_scan = None;
                self.state.visit.error = Some(error.best_message());
            }
            UiMsg::Search(target, result) => self.apply_search(target, result),
            UiMsg::Borrow(Ok(result)) => {
                self.state.borrow.submitting = false;
                self.state.pending_scan = None;
                self.state.dialog = None;
                self.state.borrow.idempotency.clear();
                self.state.borrow.identifier.clear();
                self.state.borrow.selected.clear();
                self.state.borrow.error = None;
                let message = if result.message.is_empty() {
                    format!("Peminjaman untuk {} berhasil disimpan.", result.member_name)
                } else {
                    result.message.clone()
                };
                let due = result
                    .due_at
                    .map(|date| date.format("%d/%m/%Y").to_string())
                    .unwrap_or_else(|| "-".to_string());
                self.state.toast = Some(Toast::new(
                    "Peminjaman Berhasil",
                    message,
                    format!("{} buku · Jatuh tempo: {due}", result.books_count),
                ));
                self.controller.refresh_quietly();
            }
            UiMsg::Borrow(Err(error)) => {
                self.state.borrow.submitting = false;
                self.state.pending_scan = None;
                self.state.borrow.error = Some(error.transaction_message("Peminjaman"));
            }
            UiMsg::Return(Ok(result)) => {
                self.state.returning.submitting = false;
                self.state.pending_scan = None;
                self.state.dialog = None;
                self.state.returning.idempotency.clear();
                self.state.returning.identifier.clear();
                self.state.returning.borrowed.clear();
                self.state.returning.selected_ids.clear();
                self.state.returning.error = None;
                self.state.returning.books_error = None;
                let message = if result.message.is_empty() {
                    format!("{} buku berhasil dikembalikan.", result.returned_count)
                } else {
                    result.message.clone()
                };
                self.state.toast = Some(Toast::new(
                    "Pengembalian Berhasil",
                    message,
                    format!("Anggota: {}", result.member_name),
                ));
                self.controller.refresh_quietly();
            }
            UiMsg::Return(Err(error)) => {
                self.state.returning.submitting = false;
                self.state.pending_scan = None;
                self.state.returning.error = Some(error.transaction_message("Pengembalian"));
            }
            UiMsg::Register(Ok(claim)) => {
                self.state.member.submitting = false;
                let data = (
                    self.state.member.name.clone(),
                    views::compose_member_email(&self.state),
                    self.state.member.whatsapp.clone(),
                    self.state.member.address.clone(),
                );
                self.state.last_registration = Some(data);
                self.state.member.name.clear();
                self.state.member.local_part.clear();
                self.state.member.domain = "mhs.unimal.ac.id".to_string();
                self.state.member.whatsapp.clear();
                self.state.member.address.clear();
                self.state.member.error = None;
                self.state.dialog = Some(DialogState::MemberClaim {
                    claim,
                    seconds_remaining: 0,
                    polling: false,
                    finalizing: false,
                    last_poll: Instant::now() - Duration::from_secs(3),
                });
            }
            UiMsg::Register(Err(error)) => {
                self.state.member.submitting = false;
                self.state.member.error = Some(error.best_message());
            }
            UiMsg::ClaimStatus(result) => self.apply_claim_status(result),
            UiMsg::CancelClaim(_) => {}
            UiMsg::FindMember(_) => {}
        }
    }

    fn apply_search(
        &mut self,
        target: SearchTarget,
        result: Result<KioskBookSearchResult, ApiError>,
    ) {
        match target {
            SearchTarget::BookPicker(generation) => {
                let DialogState::BookPicker {
                    generation: current,
                    results,
                    loading,
                    error,
                    ..
                } = self.state.dialog.as_mut().expect("picker dialog")
                else {
                    return;
                };
                if *current != generation {
                    return;
                }
                *loading = false;
                match result {
                    Ok(data) => {
                        *results = data.books;
                        *error = None;
                    }
                    Err(api_error) => {
                        *error = Some(api_error.best_message());
                        results.clear();
                    }
                }
            }
            SearchTarget::ReturnBooks(generation) => {
                if self.state.returning.search_generation != generation {
                    return;
                }
                self.state.returning.loading_books = false;
                match result {
                    Ok(data) => {
                        self.state.returning.selected_ids =
                            data.books.iter().map(|book| book.id).collect();
                        self.state.returning.borrowed = data.books;
                        self.state.returning.books_error = None;
                    }
                    Err(api_error) => {
                        self.state.returning.borrowed.clear();
                        self.state.returning.selected_ids.clear();
                        self.state.returning.books_error = Some(api_error.best_message());
                    }
                }
            }
        }
    }

    fn apply_claim_status(&mut self, result: Result<Option<MemberClaim>, ApiError>) {
        let DialogState::MemberClaim {
            claim,
            polling,
            finalizing,
            ..
        } = self.state.dialog.as_mut().expect("claim dialog")
        else {
            return;
        };
        *polling = false;
        let Ok(Some(updated)) = result else {
            return;
        };
        *claim = updated;
        if claim.status.is_completed() && !claim.approval_pending && !*finalizing {
            *finalizing = true;
            self.controller.cancel_member_registration();
            self.state.dialog = None;
        }
    }

    fn handle_dialog_action(&mut self, action: DialogAction) {
        match action {
            DialogAction::None => {}
            DialogAction::Dismiss => {
                self.state.dialog = None;
                self.state.pending_scan = None;
                self.state.borrow.submitting = false;
                self.state.returning.submitting = false;
                self.state.visit.submitting = false;
            }
            DialogAction::ScanPayload(payload) => self.handle_scan_payload(payload),
            DialogAction::ConfirmBooks(books) => {
                if let Some(max_books) = self.state.bootstrap().map(|b| b.loan_max_books) {
                    self.state.borrow.selected =
                        books.into_iter().take(max_books as usize).collect();
                } else {
                    self.state.borrow.selected = books;
                }
                self.state.borrow.idempotency.clear();
                self.state.borrow.error = None;
                self.state.dialog = None;
            }
            DialogAction::RunBookSearch(query) => {
                let generation = match self.state.dialog.as_mut() {
                    Some(DialogState::BookPicker { generation, .. }) => generation.wrapping_add(1),
                    _ => return,
                };
                if let Some(DialogState::BookPicker { generation: g, .. }) =
                    self.state.dialog.as_mut()
                {
                    *g = generation;
                }
                self.controller.search_books(
                    SearchTarget::BookPicker(generation),
                    query,
                    "borrow".to_string(),
                    None,
                );
            }
            DialogAction::ClaimFinalize => {
                self.controller.cancel_member_registration();
                self.state.dialog = None;
            }
            DialogAction::ClaimRestart => {
                self.state.dialog = None;
                if let Some((name, email, whatsapp, address)) = self.state.last_registration.clone()
                {
                    self.controller
                        .register_member(name, email, whatsapp, address);
                }
            }
            DialogAction::ExitConfirm => platform::request_exit(),
        }
    }

    fn handle_scan_payload(&mut self, payload: String) {
        self.state.dialog = None;
        let flow = self.state.pending_scan.take();
        match flow {
            Some(ScanFlow::MemberVisit) => {
                let purpose = if self.state.visit.quick_purpose.is_empty() {
                    "read".to_string()
                } else {
                    self.state.visit.quick_purpose.clone()
                };
                self.controller.record_member_visit(payload, purpose);
            }
            Some(ScanFlow::Borrow) => {
                if self.state.borrow.selected.is_empty()
                    || self.state.borrow.identifier.trim().is_empty()
                {
                    self.state.borrow.submitting = false;
                    return;
                }
                let ids: Vec<i64> = self
                    .state
                    .borrow
                    .selected
                    .iter()
                    .map(|book| book.id)
                    .collect();
                let identifier = self.state.borrow.identifier.trim().to_string();
                let key = self
                    .state
                    .borrow
                    .idempotency
                    .for_basis(&views::borrow_idempotency_basis(&self.state));
                self.controller.borrow(payload, identifier, ids, key);
            }
            Some(ScanFlow::Return) => {
                if self.state.returning.selected_ids.is_empty() {
                    self.state.returning.submitting = false;
                    return;
                }
                let ids: Vec<i64> = self.state.returning.selected_ids.iter().copied().collect();
                let identifier = self.state.returning.identifier.trim().to_string();
                let key = self
                    .state
                    .returning
                    .idempotency
                    .for_basis(&views::return_idempotency_basis(&self.state));
                self.controller.return_books(payload, identifier, ids, key);
            }
            None => {}
        }
    }

    fn handle_view_action(&mut self, action: ViewAction) {
        match action {
            ViewAction::None => {}
            ViewAction::SelectMenu(menu) => self.select_menu(Some(menu)),
            ViewAction::CloseMenu => self.select_menu(None),
            ViewAction::OpenExit => self.open_exit_dialog(),
            ViewAction::VisitManual => {
                if !views::validate_visit(&mut self.state) {
                    return;
                }
                let visit = &self.state.visit;
                let is_public = visit.visitor_type.as_deref() == Some("umum");
                let payload = (
                    visit.name.trim().to_string(),
                    visit.visitor_type.clone().unwrap_or_default(),
                    visit.purpose.clone().unwrap_or_default(),
                    (!is_public)
                        .then(|| visit.identity.trim().to_string())
                        .filter(|value| !value.is_empty()),
                    is_public
                        .then(|| visit.institution.trim().to_string())
                        .filter(|value| !value.is_empty()),
                    Some(visit.phone.trim().to_string()).filter(|value| !value.is_empty()),
                    Some(visit.notes.trim().to_string()).filter(|value| !value.is_empty()),
                );
                self.state.visit.submitting = true;
                self.controller.record_visit(
                    payload.0, payload.1, payload.2, payload.3, payload.4, payload.5, payload.6,
                );
            }
            ViewAction::VisitQuick => {
                self.state.pending_scan = Some(ScanFlow::MemberVisit);
                self.state.dialog = Some(DialogState::MemberKey {
                    title: "Buku Tamu Cepat".to_string(),
                    instructions: "Arahkan kode QR Member Key dari HP Anda ke scanner. Kehadiran langsung tercatat tanpa mengisi form.".to_string(),
                    hid_input: String::new(),
                    focus_requested: false,
                    webcam_enabled: false,
                    webcam_error: None,
                    webcam_preview: None,
                    webcam: None,
                });
            }
            ViewAction::Register => {
                if !views::validate_member(&mut self.state) {
                    return;
                }
                let email = views::compose_member_email(&self.state);
                self.state.member.submitting = true;
                self.controller.register_member(
                    self.state.member.name.trim().to_string(),
                    email,
                    self.state.member.whatsapp.trim().to_string(),
                    self.state.member.address.trim().to_string(),
                );
            }
            ViewAction::PickBooks => views::open_book_picker(&mut self.state),
            ViewAction::Borrow => {
                self.state.borrow.submitting = true;
                self.state.pending_scan = Some(ScanFlow::Borrow);
                self.state.dialog = Some(DialogState::MemberKey {
                    title: "Verifikasi Peminjaman".to_string(),
                    instructions: "Arahkan kode QR Member Key dari HP anggota ke scanner untuk menyelesaikan peminjaman.".to_string(),
                    hid_input: String::new(),
                    focus_requested: false,
                    webcam_enabled: false,
                    webcam_error: None,
                    webcam_preview: None,
                    webcam: None,
                });
            }
            ViewAction::Return => {
                self.state.returning.submitting = true;
                self.state.pending_scan = Some(ScanFlow::Return);
                self.state.dialog = Some(DialogState::MemberKey {
                    title: "Verifikasi Pengembalian".to_string(),
                    instructions: "Arahkan kode QR Member Key dari HP anggota ke scanner untuk menyelesaikan pengembalian.".to_string(),
                    hid_input: String::new(),
                    focus_requested: false,
                    webcam_enabled: false,
                    webcam_error: None,
                    webcam_preview: None,
                    webcam: None,
                });
            }
        }
    }

    fn select_menu(&mut self, menu: Option<Menu>) {
        if self.state.active_menu == menu {
            return;
        }
        self.state.dismiss_toast();
        self.state.active_menu = menu;
        self.state.last_activity = Instant::now();
    }

    fn open_exit_dialog(&mut self) {
        if matches!(self.state.dialog, Some(DialogState::ExitConfirm { .. })) {
            return;
        }
        self.state.dialog = Some(DialogState::ExitConfirm {
            phrase: String::new(),
        });
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let mut shortcut_action = ViewAction::None;
        let mut has_activity = false;

        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::PointerMoved(_)
                    | egui::Event::PointerButton { .. }
                    | egui::Event::MouseWheel { .. }
                    | egui::Event::Text(_) => has_activity = true,
                    egui::Event::Key {
                        key,
                        modifiers,
                        pressed: true,
                        ..
                    } => {
                        has_activity = true;
                        if *key == egui::Key::Escape {
                            if self.state.active_menu.is_some() {
                                shortcut_action = ViewAction::CloseMenu;
                            }
                            // Esc tidak menutup aplikasi.
                            continue;
                        }
                        if modifiers.alt
                            && !modifiers.ctrl
                            && !modifiers.shift
                            && !modifiers.command
                        {
                            let menu = match key {
                                egui::Key::Num1 => Some(Menu::Visit),
                                egui::Key::Num2 => Some(Menu::Member),
                                egui::Key::Num3 => Some(Menu::Borrow),
                                egui::Key::Num4 => Some(Menu::ReturnBook),
                                _ => None,
                            };
                            if let Some(menu) = menu {
                                shortcut_action = ViewAction::SelectMenu(menu);
                            }
                        }
                    }
                    _ => {}
                }
            }
        });

        if has_activity {
            self.state.last_activity = Instant::now();
        }
        if !matches!(shortcut_action, ViewAction::None) && self.state.dialog.is_none() {
            self.handle_view_action(shortcut_action);
        }
    }

    fn render_content(&mut self, ui: &mut Ui) {
        let offline = self.state.is_offline();
        let mut menu_action = ViewAction::None;
        let mut content_action = ViewAction::None;

        // Latar penuh, lalu dua kartu dengan geometri tetap seperti Flutter:
        // padding luar 16, menu 340, jarak 16, konten mengisi sisanya.
        let full = ui.max_rect();
        ui.painter()
            .rect_filled(full, CornerRadius::ZERO, theme::BACKGROUND);
        ui.allocate_rect(full, Sense::hover());

        let mut area = full.shrink(16.0);
        if offline {
            let banner_rect = Rect::from_min_size(area.min, vec2(area.width(), 48.0));
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(banner_rect)
                    .layout(Layout::top_down(Align::LEFT)),
                |ui| {
                    ui.set_clip_rect(banner_rect);
                    offline_banner(ui);
                },
            );
            area.min.y += 64.0;
        }

        let menu_rect = Rect::from_min_size(area.min, vec2(340.0, area.height()));
        let content_rect = Rect::from_min_max(pos2(menu_rect.right() + 16.0, area.top()), area.max);

        card(ui, menu_rect, 20.0, |ui| {
            menu_action = views::menu_panel(ui, &mut self.state);
        });

        card(ui, content_rect, 24.0, |ui| match self.state.status {
            Status::Initializing => {
                ui.vertical_centered(|ui| {
                    ui.add_space(140.0);
                    ui.add(egui::Spinner::new().size(30.0).color(theme::PRIMARY));
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("Menyiapkan kiosk...")
                            .size(14.0)
                            .color(theme::MUTED),
                    );
                });
            }
            Status::Error => {
                ui.vertical_centered(|ui| {
                    ui.add_space(60.0);
                    ui.allocate_ui_with_layout(
                        vec2(480.0, 420.0),
                        Layout::top_down(Align::Center),
                        |ui| {
                            Frame::new()
                                .fill(theme::SURFACE)
                                .stroke(Stroke::new(1.0, theme::BORDER))
                                .corner_radius(24.0)
                                .inner_margin(Margin::same(30))
                                .show(ui, |ui| {
                                    ui.set_min_width(420.0);
                                    ui.vertical_centered(|ui| {
                                        ui.label(theme::icon(
                                            theme::icons::CLOUD_OFF,
                                            54.0,
                                            theme::DANGER,
                                        ));
                                        ui.add_space(16.0);
                                        ui.label(
                                            RichText::new("Tidak Dapat Terhubung")
                                                .font(theme::bold(20.0)),
                                        );
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new(
                                                self.state
                                                    .startup_error
                                                    .as_deref()
                                                    .unwrap_or("Terjadi kesalahan tak terduga."),
                                            )
                                            .size(13.5)
                                            .color(theme::MUTED),
                                        );
                                        ui.add_space(22.0);
                                        if action_button_icon(
                                            ui,
                                            theme::icons::REFRESH,
                                            "Coba Lagi",
                                            "Memuat...",
                                            false,
                                            true,
                                        ) {
                                            self.state.status = Status::Initializing;
                                            self.controller.initialize();
                                        }
                                    });
                                });
                        },
                    );
                });
            }
            Status::Ready => {
                if let Some(menu) = self.state.active_menu {
                    content_action =
                        render_active_view(ui, &mut self.state, &self.controller, menu, offline);
                } else {
                    views::attract(ui, &self.state);
                }
            }
        });

        if !matches!(menu_action, ViewAction::None) {
            self.handle_view_action(menu_action);
        }
        if !matches!(content_action, ViewAction::None) {
            self.handle_view_action(content_action);
        }
    }
}

/// Kartu putih membulat dengan padding dalam, digambar pada rect tetap.
fn card(ui: &mut Ui, rect: Rect, padding: f32, add_contents: impl FnOnce(&mut Ui)) {
    let corner = CornerRadius::same(20);
    let painter = ui.painter();
    painter.rect_filled(rect, corner, theme::SURFACE);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(padding);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::LEFT)),
        |ui| {
            ui.set_clip_rect(inner);
            add_contents(ui);
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn render_active_view(
    ui: &mut Ui,
    state: &mut AppState,
    controller: &Controller,
    menu: Menu,
    offline: bool,
) -> ViewAction {
    let mut close_clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        icon_tile(ui, views::menu_glyph(menu), 21.0, 42.0, true);
        ui.add_space(14.0);
        let width = (ui.available_width() - 100.0).max(160.0);
        ui.allocate_ui_with_layout(
            vec2(width, 46.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.add_space(1.0);
                ui.label(RichText::new(menu.label()).font(theme::bold(19.0)));
                ui.add_space(2.0);
                ui.label(RichText::new(menu.helper()).size(12.5).color(theme::MUTED));
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close_clicked = views::close_button(ui);
        });
    });
    ui.add_space(14.0);
    ui.separator();
    ui.add_space(14.0);

    if close_clicked {
        return ViewAction::CloseMenu;
    }

    match menu {
        Menu::Visit => {
            let visitor = state
                .bootstrap()
                .map(|b| b.visitor_type_options.clone())
                .unwrap_or_default();
            let purpose = state
                .bootstrap()
                .map(|b| b.purpose_options.clone())
                .unwrap_or_default();
            views::visit_form(ui, state, controller, &visitor, &purpose, offline)
        }
        Menu::Member => views::member_form(ui, state, controller, offline),
        Menu::Borrow => {
            let max = state.bootstrap().map(|b| b.loan_max_books).unwrap_or(3);
            views::borrow_form(ui, state, offline, max)
        }
        Menu::ReturnBook => views::return_form(ui, state, controller, offline),
    }
}

impl eframe::App for KioskApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.state.now = Local::now();

        while let Ok(message) = self.rx.try_recv() {
            self.apply_message(message);
        }

        self.handle_input(ctx);

        if platform::take_close_request() {
            self.open_exit_dialog();
        }

        if let Some(started) = self.state.logo_press {
            if started.elapsed() >= Duration::from_secs(3) {
                self.state.logo_press = None;
                self.open_exit_dialog();
            }
        }

        if self.state.active_menu.is_some()
            && self.state.last_activity.elapsed()
                >= Duration::from_secs(self.controller.config.idle_timeout_seconds)
        {
            self.select_menu(None);
        }

        self.poll_claim();

        if self
            .state
            .toast
            .as_ref()
            .is_some_and(|current| current.created.elapsed().as_secs_f32() >= Toast::DURATION_SECS)
        {
            self.state.toast = None;
        }

        ctx.request_repaint_after(Duration::from_millis(200));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_content(ui);

        let ctx = ui.ctx().clone();
        if self.state.dialog.is_some() {
            let action = dialogs::render(&ctx, &mut self.state, &self.controller.config);
            self.handle_dialog_action(action);
        }

        if let Some(current) = self.state.toast.as_ref() {
            toast(&ctx, current);
        }
    }
}

impl KioskApp {
    fn poll_claim(&mut self) {
        let should_poll = match self.state.dialog.as_ref() {
            Some(DialogState::MemberClaim {
                claim,
                polling,
                finalizing,
                last_poll,
                ..
            }) => {
                !*polling
                    && !*finalizing
                    && claim.status == crate::models::MemberClaimStatus::Pending
                    && last_poll.elapsed() >= Duration::from_secs(3)
            }
            _ => false,
        };
        if should_poll {
            if let Some(DialogState::MemberClaim {
                polling, last_poll, ..
            }) = self.state.dialog.as_mut()
            {
                *polling = true;
                *last_poll = Instant::now();
            }
            self.controller.member_registration_status();
        }
    }
}
