//! State UI kiosk dan pesan hasil operasi asynchronous.

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::time::Instant;

use crate::api::ApiError;
use crate::api::idempotency::IdempotencyKey;
use crate::models::*;
use crate::webcam::WebcamSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Initializing,
    Ready,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Online,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Visit,
    Member,
    Borrow,
    ReturnBook,
}

impl Menu {
    pub const ALL: [Menu; 4] = [Menu::Visit, Menu::Member, Menu::Borrow, Menu::ReturnBook];

    pub fn label(self) -> &'static str {
        match self {
            Self::Visit => "Buku Tamu",
            Self::Member => "Daftar Anggota",
            Self::Borrow => "Pinjam Buku",
            Self::ReturnBook => "Kembalikan Buku",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Visit => "Catat kunjungan",
            Self::Member => "Pendaftaran anggota baru",
            Self::Borrow => "Peminjaman mandiri",
            Self::ReturnBook => "Pengembalian buku",
        }
    }

    pub fn helper(self) -> &'static str {
        match self {
            Self::Visit => "Isi data singkat untuk mencatat kehadiran Anda di Ruang Baca.",
            Self::Member => "Lengkapi data identitas, lalu tautkan dengan akun Google Anda.",
            Self::Borrow => {
                "Masukkan identitas anggota, pilih buku fisik, lalu konfirmasi dengan scan Member Key di HP."
            }
            Self::ReturnBook => {
                "Masukkan identitas anggota, pilih buku yang dikembalikan, lalu konfirmasi dengan scan Member Key di HP."
            }
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Self::Visit => "Alt+1",
            Self::Member => "Alt+2",
            Self::Borrow => "Alt+3",
            Self::ReturnBook => "Alt+4",
        }
    }

    pub fn from_digit(digit: char) -> Option<Self> {
        match digit {
            '1' => Some(Self::Visit),
            '2' => Some(Self::Member),
            '3' => Some(Self::Borrow),
            '4' => Some(Self::ReturnBook),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Success,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub title: String,
    pub message: String,
    pub detail: String,
    pub tone: Tone,
    pub created: Instant,
}

impl Toast {
    pub const DURATION_SECS: f32 = 5.0;

    pub fn new(
        title: impl Into<String>,
        message: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            detail: detail.into(),
            tone: Tone::Success,
            created: Instant::now(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanFlow {
    Borrow,
    Return,
    MemberVisit,
}

#[derive(Debug)]
pub struct VisitState {
    pub name: String,
    pub identity: String,
    pub institution: String,
    pub phone: String,
    pub notes: String,
    pub visitor_type: Option<String>,
    pub purpose: Option<String>,
    pub quick_purpose: String,
    pub submitting: bool,
    pub error: Option<String>,
    pub field_errors: Vec<String>,
}

impl Default for VisitState {
    fn default() -> Self {
        Self {
            name: String::new(),
            identity: String::new(),
            institution: String::new(),
            phone: String::new(),
            notes: String::new(),
            visitor_type: None,
            purpose: None,
            quick_purpose: "read".to_string(),
            submitting: false,
            error: None,
            field_errors: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct MemberState {
    pub name: String,
    pub local_part: String,
    pub domain: String,
    pub whatsapp: String,
    pub address: String,
    pub submitting: bool,
    pub error: Option<String>,
    pub field_errors: Vec<String>,
}

impl Default for MemberState {
    fn default() -> Self {
        Self {
            name: String::new(),
            local_part: String::new(),
            domain: "mhs.unimal.ac.id".to_string(),
            whatsapp: String::new(),
            address: String::new(),
            submitting: false,
            error: None,
            field_errors: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct BorrowState {
    pub identifier: String,
    pub selected: Vec<KioskBook>,
    pub submitting: bool,
    pub error: Option<String>,
    pub idempotency: IdempotencyKey,
}

impl Default for BorrowState {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            selected: Vec::new(),
            submitting: false,
            error: None,
            idempotency: IdempotencyKey::default(),
        }
    }
}

#[derive(Debug)]
pub struct ReturnState {
    pub identifier: String,
    pub borrowed: Vec<KioskBook>,
    pub selected_ids: HashSet<i64>,
    pub loading_books: bool,
    pub submitting: bool,
    pub books_error: Option<String>,
    pub error: Option<String>,
    pub idempotency: IdempotencyKey,
    /// Increment untuk membatalkan respons pencarian yang sudah kedaluwarsa.
    pub search_generation: u64,
    pub last_requested: String,
    pub changed_at: Option<Instant>,
}

impl Default for ReturnState {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            borrowed: Vec::new(),
            selected_ids: HashSet::new(),
            loading_books: false,
            submitting: false,
            books_error: None,
            error: None,
            idempotency: IdempotencyKey::default(),
            search_generation: 0,
            last_requested: String::new(),
            changed_at: None,
        }
    }
}

pub enum DialogState {
    BookPicker {
        query: String,
        results: Vec<KioskBook>,
        selected: HashSet<i64>,
        loading: bool,
        error: Option<String>,
        generation: u64,
        last_requested: String,
        changed_at: Option<Instant>,
    },
    MemberKey {
        title: String,
        instructions: String,
        hid_input: String,
        focus_requested: bool,
        webcam_enabled: bool,
        webcam_error: Option<String>,
        webcam_preview: Option<(u32, u32, Vec<u8>)>,
        webcam: Option<WebcamSession>,
    },
    MemberClaim {
        claim: MemberClaim,
        seconds_remaining: i64,
        polling: bool,
        finalizing: bool,
        last_poll: Instant,
    },
    ExitConfirm {
        phrase: String,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum SearchTarget {
    BookPicker(u64),
    ReturnBooks(u64),
}

/// Hasil operasi async yang dikirim balik ke UI.
pub enum UiMsg {
    InitialBootstrap(Result<BootstrapData, ApiError>),
    RefreshBootstrap(Result<BootstrapData, ApiError>),
    ConnectionCheck(Result<BootstrapData, ApiError>),
    Visit(Result<VisitResult, ApiError>),
    MemberVisit(Result<VisitResult, ApiError>),
    Search(SearchTarget, Result<KioskBookSearchResult, ApiError>),
    Borrow(Result<LoanResult, ApiError>),
    Return(Result<ReturnResult, ApiError>),
    Register(Result<MemberClaim, ApiError>),
    ClaimStatus(Result<Option<MemberClaim>, ApiError>),
    CancelClaim(Result<(), ApiError>),
    FindMember(Result<Option<KioskMemberPreview>, ApiError>),
}

pub type UiSender = Sender<UiMsg>;

/// State global aplikasi.
pub struct AppState {
    pub status: Status,
    pub startup_error: Option<String>,
    pub connection: ConnectionState,
    pub bootstrap: Option<BootstrapData>,
    pub active_menu: Option<Menu>,
    pub toast: Option<Toast>,
    pub visit: VisitState,
    pub member: MemberState,
    pub borrow: BorrowState,
    pub returning: ReturnState,
    pub dialog: Option<DialogState>,
    pub pending_scan: Option<ScanFlow>,
    pub last_registration: Option<(String, String, String, String)>,
    pub now: chrono::DateTime<chrono::Local>,
    pub last_activity: Instant,
    pub logo_press: Option<Instant>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            status: Status::Initializing,
            startup_error: None,
            connection: ConnectionState::Online,
            bootstrap: None,
            active_menu: None,
            toast: None,
            visit: VisitState::default(),
            member: MemberState::default(),
            borrow: BorrowState::default(),
            returning: ReturnState::default(),
            dialog: None,
            pending_scan: None,
            last_registration: None,
            now: chrono::Local::now(),
            last_activity: Instant::now(),
            logo_press: None,
        }
    }

    pub fn is_offline(&self) -> bool {
        self.connection == ConnectionState::Offline
    }

    pub fn bootstrap(&self) -> Option<&BootstrapData> {
        self.bootstrap.as_ref()
    }

    pub fn dismiss_toast(&mut self) {
        self.toast = None;
    }
}
