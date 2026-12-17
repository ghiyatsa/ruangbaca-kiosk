//! Model data kiosk; bentuknya mengikuti respons API `/api/kiosk/*`.
//!
//! Server mencampur `snake_case` dan `camelCase`, jadi pemetaan dilakukan
//! secara eksplisit dan toleran terhadap kedua bentuk — sama seperti yang
//! dilakukan aplikasi Flutter sebelumnya.

use chrono::{DateTime, Local, NaiveDateTime};
use serde_json::Value;

fn get<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    let object = value.as_object()?;
    keys.iter()
        .find_map(|key| object.get(*key).filter(|found| !found.is_null()))
}

pub fn str_at(value: &Value, keys: &[&str], fallback: &str) -> String {
    match get(value, keys) {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => fallback.to_string(),
    }
}

pub fn opt_str_at(value: &Value, keys: &[&str]) -> Option<String> {
    match get(value, keys) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        Some(other) => {
            let text = other.to_string();
            (!text.is_empty()).then_some(text)
        }
        None => None,
    }
}

pub fn int_at(value: &Value, keys: &[&str], fallback: i64) -> i64 {
    match get(value, keys) {
        Some(Value::Number(number)) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|n| n as i64))
            .unwrap_or(fallback),
        Some(Value::String(text)) => text.trim().parse().unwrap_or(fallback),
        _ => fallback,
    }
}

pub fn bool_at(value: &Value, keys: &[&str], fallback: bool) -> bool {
    match get(value, keys) {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::String(text)) => matches!(text.trim(), "true" | "1"),
        Some(Value::Number(number)) => number.as_i64().unwrap_or(0) != 0,
        _ => fallback,
    }
}

pub fn date_at(value: &Value, keys: &[&str]) -> Option<DateTime<Local>> {
    let text = opt_str_at(value, keys)?;
    if let Ok(date) = DateTime::parse_from_rfc3339(&text) {
        return Some(date.with_timezone(&Local));
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S"] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(&text, format) {
            if let Some(local) = naive.and_local_timezone(Local).earliest() {
                return Some(local);
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

fn parse_options(value: Option<&Value>) -> Vec<SelectOption> {
    match value {
        Some(Value::Object(map)) => map
            .iter()
            .map(|(key, label)| SelectOption {
                value: key.clone(),
                label: label.as_str().unwrap_or(key).to_string(),
            })
            .collect(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| {
                let value = str_at(item, &["value"], "");
                (!value.is_empty()).then(|| SelectOption {
                    label: str_at(item, &["label"], &value),
                    value,
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[derive(Debug, Clone)]
pub struct KioskSession {
    pub timezone: String,
    pub operating_open_time: String,
    pub operating_close_time: String,
    pub within_operating_hours: bool,
    pub session_expires_at_iso: Option<String>,
}

impl KioskSession {
    pub fn from_json(value: &Value) -> Self {
        Self {
            timezone: str_at(value, &["timezone"], "Asia/Jakarta"),
            operating_open_time: str_at(
                value,
                &["operatingOpenTime", "operating_open_time"],
                "07:00",
            ),
            operating_close_time: str_at(
                value,
                &["operatingCloseTime", "operating_close_time"],
                "21:00",
            ),
            within_operating_hours: bool_at(
                value,
                &["withinOperatingHours", "within_operating_hours"],
                false,
            ),
            session_expires_at_iso: opt_str_at(
                value,
                &["sessionExpiresAtIso", "session_expires_at"],
            ),
        }
    }

    pub fn unknown() -> Self {
        Self {
            timezone: "Asia/Jakarta".to_string(),
            operating_open_time: "--:--".to_string(),
            operating_close_time: "--:--".to_string(),
            within_operating_hours: true,
            session_expires_at_iso: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct KioskStats {
    pub device_id: String,
    pub ip_address: String,
    pub today_visits: i64,
    pub today_borrowed: i64,
    pub today_returned: i64,
}

impl KioskStats {
    pub fn from_json(value: &Value) -> Self {
        Self {
            device_id: str_at(value, &["deviceId", "device_id"], "KIOSK-01"),
            ip_address: str_at(value, &["ipAddress", "ip_address"], ""),
            today_visits: int_at(value, &["todayVisits", "visits_today"], 0),
            today_borrowed: int_at(value, &["todayBorrowed", "books_borrowed_today"], 0),
            today_returned: int_at(value, &["todayReturned", "books_returned_today"], 0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BootstrapData {
    pub loan_max_books: i64,
    pub visitor_type_options: Vec<SelectOption>,
    pub purpose_options: Vec<SelectOption>,
    pub session: KioskSession,
    pub stats: KioskStats,
}

impl BootstrapData {
    pub fn from_json(value: &Value) -> Self {
        let empty = Value::Object(Default::default());
        Self {
            loan_max_books: int_at(value, &["loan_max_books", "loanMaxBooks"], 3).clamp(1, 20),
            visitor_type_options: parse_options(get(
                value,
                &["visitor_type_options", "visitorTypeOptions"],
            )),
            purpose_options: parse_options(get(value, &["purpose_options", "purposeOptions"])),
            session: KioskSession::from_json(get(value, &["session"]).unwrap_or(&empty)),
            stats: KioskStats::from_json(get(value, &["stats"]).unwrap_or(&empty)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct KioskBook {
    pub id: i64,
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: Option<String>,
    pub isbn: Option<String>,
    pub issn: Option<String>,
    pub cover_image_url: Option<String>,
    pub authors: Vec<String>,
    pub items_count: i64,
    pub available_items_count: i64,
    pub is_borrowable: bool,
    pub is_available: bool,
}

impl KioskBook {
    pub fn from_json(value: &Value) -> Self {
        let mut authors = Vec::new();
        if let Some(Value::Array(items)) = get(value, &["authors"]) {
            for item in items {
                match item {
                    Value::Object(_) => {
                        if let Some(name) = opt_str_at(item, &["name"]) {
                            authors.push(name);
                        }
                    }
                    Value::Null => {}
                    Value::String(text) => authors.push(text.clone()),
                    other => authors.push(other.to_string()),
                }
            }
        }

        Self {
            id: int_at(value, &["id"], 0),
            title: str_at(value, &["title"], "Tanpa judul"),
            subtitle: opt_str_at(value, &["subtitle"]),
            slug: opt_str_at(value, &["slug"]),
            isbn: opt_str_at(value, &["isbn"]),
            issn: opt_str_at(value, &["issn"]),
            cover_image_url: opt_str_at(value, &["coverImageUrl", "cover_url"]),
            authors,
            items_count: int_at(value, &["itemsCount", "items_count"], 0),
            available_items_count: int_at(
                value,
                &["availableItemsCount", "available_items_count"],
                0,
            ),
            is_borrowable: bool_at(value, &["isBorrowable", "is_borrowable"], true),
            is_available: bool_at(value, &["isAvailable", "is_available"], false),
        }
    }

    pub fn authors_label(&self) -> String {
        if self.authors.is_empty() {
            "Penulis belum tersedia".to_string()
        } else {
            self.authors.join(", ")
        }
    }

    pub fn identifier_label(&self) -> String {
        if let Some(isbn) = &self.isbn {
            if !isbn.is_empty() {
                return format!("ISBN {isbn}");
            }
        }
        if let Some(issn) = &self.issn {
            if !issn.is_empty() {
                return format!("ISSN {issn}");
            }
        }
        "Tanpa ISBN/ISSN".to_string()
    }
}

#[derive(Debug, Clone, Default)]
pub struct KioskBookSearchResult {
    pub books: Vec<KioskBook>,
}

impl KioskBookSearchResult {
    pub fn from_json(value: &Value) -> Self {
        let books = match get(value, &["books"]) {
            Some(Value::Array(items)) => items.iter().map(KioskBook::from_json).collect(),
            _ => Vec::new(),
        };
        Self { books }
    }
}

#[derive(Debug, Clone)]
pub struct KioskMemberPreview {
    pub name: String,
    pub has_email: bool,
    pub email_domain: Option<String>,
    pub whatsapp_masked: Option<String>,
}

impl KioskMemberPreview {
    pub fn from_json(value: &Value) -> Self {
        Self {
            name: str_at(value, &["name"], ""),
            has_email: bool_at(value, &["hasEmail", "has_email"], false),
            email_domain: opt_str_at(value, &["emailDomain", "email_domain"]),
            whatsapp_masked: opt_str_at(value, &["whatsappMasked", "whatsapp_masked"]),
        }
    }
}

#[derive(Debug, Clone)]
pub struct VisitResult {
    pub id: i64,
    pub name: String,
    pub visited_at: Option<DateTime<Local>>,
}

impl VisitResult {
    pub fn from_json(value: &Value) -> Self {
        Self {
            id: int_at(value, &["id"], 0),
            name: str_at(value, &["name"], ""),
            visited_at: date_at(value, &["visited_at", "visitedAt"]),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoanResult {
    pub id: i64,
    pub member_name: String,
    pub books_count: i64,
    pub borrowed_at: Option<DateTime<Local>>,
    pub due_at: Option<DateTime<Local>>,
    pub message: String,
}

impl LoanResult {
    pub fn from_json(value: &Value) -> Self {
        let empty = Value::Object(Default::default());
        let loan = get(value, &["loan"]).unwrap_or(&empty);
        let member = get(loan, &["member"]).unwrap_or(&empty);
        Self {
            id: int_at(loan, &["id"], 0),
            member_name: str_at(member, &["name"], ""),
            books_count: int_at(loan, &["books_count", "booksCount"], 0),
            borrowed_at: date_at(loan, &["borrowed_at", "borrowedAt"]),
            due_at: date_at(loan, &["due_at", "dueAt"]),
            message: str_at(value, &["message"], ""),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReturnResult {
    pub returned_count: i64,
    pub member_name: String,
    pub member_id: Option<i64>,
    pub message: String,
}

impl ReturnResult {
    pub fn from_json(value: &Value) -> Self {
        let empty = Value::Object(Default::default());
        let member = get(value, &["member"]).unwrap_or(&empty);
        Self {
            returned_count: int_at(value, &["returned_count", "returnedCount"], 0),
            member_name: str_at(member, &["name"], ""),
            member_id: get(member, &["id"]).and_then(Value::as_i64).or_else(|| {
                get(member, &["id"])
                    .and_then(Value::as_str)
                    .and_then(|text| text.trim().parse().ok())
            }),
            message: str_at(value, &["message"], ""),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberClaimStatus {
    Pending,
    Linked,
    Claimed,
    Expired,
    Failed,
    Unknown,
}

impl MemberClaimStatus {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.unwrap_or("") {
            "pending" => Self::Pending,
            "linked" => Self::Linked,
            "claimed" => Self::Claimed,
            "expired" => Self::Expired,
            "failed" => Self::Failed,
            _ => Self::Unknown,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Menunggu scan",
            Self::Linked | Self::Claimed => "Terhubung",
            Self::Expired => "Kedaluwarsa",
            Self::Failed => "Gagal",
            Self::Unknown => "Tidak diketahui",
        }
    }

    pub fn is_completed(self) -> bool {
        matches!(self, Self::Linked | Self::Claimed)
    }
}

#[derive(Debug, Clone)]
pub struct MemberClaim {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub whatsapp: String,
    pub address: String,
    pub link_url: Option<String>,
    pub qr_svg: Option<String>,
    pub status: MemberClaimStatus,
    pub expires_at: Option<DateTime<Local>>,
    pub claimed_at: Option<DateTime<Local>>,
    pub last_error_message: Option<String>,
    pub last_error_at: Option<DateTime<Local>>,
    pub approval_pending: bool,
}

impl MemberClaim {
    pub fn from_json(value: &Value) -> Self {
        Self {
            id: int_at(value, &["id"], 0),
            name: str_at(value, &["name"], ""),
            email: str_at(value, &["email"], ""),
            whatsapp: str_at(value, &["whatsapp"], ""),
            address: str_at(value, &["address"], ""),
            link_url: opt_str_at(value, &["linkUrl", "link_url"]),
            qr_svg: opt_str_at(value, &["qrSvg", "qr_svg"]),
            status: MemberClaimStatus::parse(get(value, &["status"]).and_then(Value::as_str)),
            expires_at: date_at(value, &["expiresAt", "expires_at"]),
            claimed_at: date_at(value, &["claimedAt", "claimed_at"]),
            last_error_message: opt_str_at(value, &["lastErrorMessage", "last_error_message"]),
            last_error_at: date_at(value, &["lastErrorAt", "last_error_at"]),
            approval_pending: bool_at(value, &["approvalPending", "approval_pending"], false),
        }
    }

    pub fn from_status_json(value: &Value) -> Self {
        Self {
            id: int_at(value, &["id"], 0),
            status: MemberClaimStatus::parse(get(value, &["status"]).and_then(Value::as_str)),
            approval_pending: bool_at(value, &["approval_pending", "approvalPending"], false),
            last_error_message: opt_str_at(value, &["last_error_message", "lastErrorMessage"]),
            ..Self::empty()
        }
    }

    fn empty() -> Self {
        Self {
            id: 0,
            name: String::new(),
            email: String::new(),
            whatsapp: String::new(),
            address: String::new(),
            link_url: None,
            qr_svg: None,
            status: MemberClaimStatus::Pending,
            expires_at: None,
            claimed_at: None,
            last_error_message: None,
            last_error_at: None,
            approval_pending: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bootstrap_accepts_mixed_key_styles() {
        let data = BootstrapData::from_json(&json!({
            "loan_max_books": 5,
            "visitor_type_options": {
                "mahasiswa": "Mahasiswa",
                "umum": "Umum"
            },
            "purpose_options": [
                { "value": "read", "label": "Membaca" }
            ],
            "session": {
                "timezone": "Asia/Jakarta",
                "operatingOpenTime": "07:00",
                "operatingCloseTime": "21:00",
                "withinOperatingHours": true
            },
            "stats": {
                "todayVisits": 12,
                "books_borrowed_today": 4
            }
        }));
        assert_eq!(data.loan_max_books, 5);
        assert_eq!(data.visitor_type_options.len(), 2);
        assert_eq!(data.purpose_options[0].label, "Membaca");
        assert!(data.session.within_operating_hours);
        assert_eq!(data.stats.today_visits, 12);
        assert_eq!(data.stats.today_borrowed, 4);
    }

    #[test]
    fn book_parses_authors_and_labels() {
        let book = KioskBook::from_json(&json!({
            "id": 42,
            "title": "Algoritma",
            "authors": [{ "name": "Rinaldi Munir" }, "Penulis Tambahan"],
            "isbn": "978-123",
            "availableItemsCount": 2,
            "itemsCount": 3
        }));
        assert_eq!(book.authors_label(), "Rinaldi Munir, Penulis Tambahan");
        assert_eq!(book.identifier_label(), "ISBN 978-123");
        assert_eq!(book.available_items_count, 2);
    }

    #[test]
    fn claim_status_uses_snake_case_fields() {
        let claim = MemberClaim::from_status_json(&json!({
            "id": 88,
            "status": "claimed",
            "approval_pending": true,
            "last_error_message": null
        }));
        assert_eq!(claim.id, 88);
        assert!(claim.status.is_completed());
        assert!(claim.approval_pending);
    }
}
