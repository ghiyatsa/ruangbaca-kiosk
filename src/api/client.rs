//! Klien HTTP untuk API kiosk Laravel (`/api/kiosk/*`).

use std::collections::HashMap;
use std::time::Duration;

use reqwest::{Method, Url};
use serde_json::{Map, Value, json};

use super::error::ApiError;
use crate::config::AppConfig;
use crate::models::{
    BootstrapData, KioskBookSearchResult, KioskMemberPreview, LoanResult, MemberClaim,
    ReturnResult, VisitResult,
};

#[derive(Debug, Clone)]
pub struct KioskApi {
    config: AppConfig,
    client: reqwest::Client,
}

impl KioskApi {
    pub fn new(config: &AppConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_seconds))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            config: config.clone(),
            client,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    fn url(&self, path: &str, query: &[(&str, String)]) -> Result<Url, ApiError> {
        let cleaned = path.trim_start_matches('/');
        let raw = format!("{}/{cleaned}", self.config.base_url);
        let mut url = Url::parse(&raw).map_err(|_| ApiError::new("Alamat server tidak valid."))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query {
                pairs.append_pair(key, value);
            }
        }
        Ok(url)
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
        extra_header: Option<(&str, &str)>,
    ) -> Result<Value, ApiError> {
        let url = self.url(path, query)?;
        let mut request = self
            .client
            .request(method, url)
            .header("Accept", "application/json")
            .header("X-Requested-With", "XMLHttpRequest");

        if self.config.has_api_key() {
            request = request.header("X-Kiosk-Api-Key", self.config.api_key.as_str());
        }
        if let Some(token) = self.config.device_token.as_deref() {
            if !token.trim().is_empty() {
                request = request.header("X-Kiosk-Device-Token", token);
            }
        }
        if let Some((name, value)) = extra_header {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request.send().await.map_err(|error| {
            if error.is_timeout() {
                ApiError::connection("Server tidak merespons. Periksa koneksi jaringan kiosk.")
            } else if error.is_connect() {
                ApiError::connection(format!(
                    "Tidak dapat terhubung ke server ({}). Pastikan jaringan perpustakaan aktif.",
                    self.config.base_url
                ))
            } else {
                ApiError::connection(format!("Gangguan koneksi: {error}"))
            }
        })?;

        let status = response.status().as_u16();
        let raw = response.text().await.unwrap_or_default();
        let payload = if raw.trim().is_empty() {
            Value::Object(Map::new())
        } else {
            match serde_json::from_str::<Value>(raw.trim()) {
                Ok(Value::Object(map)) => Value::Object(map),
                Ok(other) => json!({ "data": other }),
                Err(_) => {
                    if (400..600).contains(&status) {
                        return Err(ApiError {
                            message: format!("Server mengembalikan galat ({status})."),
                            status_code: Some(status),
                            errors: HashMap::new(),
                            is_connection_error: false,
                        });
                    }
                    return Err(ApiError::new("Respons server tidak dapat dibaca."));
                }
            }
        };

        if (200..300).contains(&status) {
            return Ok(payload);
        }

        Err(self.to_api_error(status, &payload))
    }

    fn to_api_error(&self, status: u16, payload: &Value) -> ApiError {
        let mut errors: HashMap<String, Vec<String>> = HashMap::new();
        if let Some(Value::Object(raw_errors)) = payload.get("errors") {
            for (key, value) in raw_errors {
                let messages = match value {
                    Value::Array(items) => items
                        .iter()
                        .map(|item| item.as_str().unwrap_or(&item.to_string()).to_string())
                        .collect(),
                    Value::Null => Vec::new(),
                    other => vec![other.as_str().unwrap_or(&other.to_string()).to_string()],
                };
                if !messages.is_empty() {
                    errors.insert(key.clone(), messages);
                }
            }
        }

        let server_message = payload
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string);
        let fallback = match status {
            401 => "Perangkat kiosk tidak terautentikasi.",
            403 => "Akses kiosk hanya diizinkan dari jaringan internal perpustakaan.",
            429 => "Terlalu banyak permintaan. Tunggu sebentar lalu coba lagi.",
            503 => "Layanan kiosk sedang tidak tersedia.",
            422 => "Data yang diberikan tidak valid.",
            _ => "Terjadi kesalahan.",
        };
        let message = server_message.unwrap_or_else(|| {
            if fallback == "Terjadi kesalahan." {
                format!("Terjadi kesalahan ({status}).")
            } else {
                fallback.to_string()
            }
        });

        ApiError {
            message,
            status_code: Some(status),
            errors,
            is_connection_error: false,
        }
    }

    /// Data awal aplikasi (jam operasional, opsi form, batas pinjam, statistik).
    pub async fn bootstrap(&self) -> Result<BootstrapData, ApiError> {
        let value = self
            .send(Method::GET, "api/kiosk/bootstrap", &[], None, None)
            .await?;
        Ok(BootstrapData::from_json(&value))
    }

    /// Catat kunjungan perpustakaan.
    #[allow(clippy::too_many_arguments)]
    pub async fn store_visit(
        &self,
        name: &str,
        visitor_type: &str,
        purpose: &str,
        identity_number: Option<&str>,
        institution: Option<&str>,
        phone: Option<&str>,
        notes: Option<&str>,
    ) -> Result<VisitResult, ApiError> {
        let mut body = Map::new();
        body.insert("name".into(), json!(name));
        body.insert("visitor_type".into(), json!(visitor_type));
        body.insert("purpose".into(), json!(purpose));
        for (key, value) in [
            ("identity_number", identity_number),
            ("institution", institution),
            ("phone", phone),
            ("notes", notes),
        ] {
            if let Some(value) = value {
                if !value.is_empty() {
                    body.insert(key.into(), json!(value));
                }
            }
        }

        let value = self
            .send(
                Method::POST,
                "api/kiosk/visits",
                &[],
                Some(Value::Object(body)),
                None,
            )
            .await?;
        Ok(VisitResult::from_json(
            value.get("visit").unwrap_or(&Value::Null),
        ))
    }

    /// Buku tamu cepat: kunjungan dari scan Member Key anggota.
    pub async fn store_member_visit(
        &self,
        verification_payload: &str,
        purpose: Option<&str>,
    ) -> Result<VisitResult, ApiError> {
        let mut body = Map::new();
        body.insert("verification_payload".into(), json!(verification_payload));
        if let Some(purpose) = purpose {
            if !purpose.is_empty() {
                body.insert("purpose".into(), json!(purpose));
            }
        }

        let value = self
            .send(
                Method::POST,
                "api/kiosk/visits/member",
                &[],
                Some(Value::Object(body)),
                None,
            )
            .await?;
        Ok(VisitResult::from_json(
            value.get("visit").unwrap_or(&Value::Null),
        ))
    }

    /// Cari buku. `mode = return` mewajibkan `member_identifier`.
    pub async fn search_books(
        &self,
        query: &str,
        mode: &str,
        member_identifier: Option<&str>,
    ) -> Result<KioskBookSearchResult, ApiError> {
        let mut params = vec![("q", query.to_string()), ("mode", mode.to_string())];
        if let Some(identifier) = member_identifier {
            if !identifier.is_empty() {
                params.push(("member_identifier", identifier.to_string()));
            }
        }
        let value = self
            .send(Method::GET, "api/kiosk/books/search", &params, None, None)
            .await?;
        Ok(KioskBookSearchResult::from_json(&value))
    }

    /// Pinjam buku via QR verifikasi anggota.
    pub async fn borrow(
        &self,
        verification_payload: &str,
        member_identifier: &str,
        book_ids: &[i64],
        idempotency_key: Option<&str>,
    ) -> Result<LoanResult, ApiError> {
        let body = json!({
            "verification_payload": verification_payload,
            "member_identifier": member_identifier,
            "book_ids": book_ids,
        });
        let value = self
            .send(
                Method::POST,
                "api/kiosk/loans/borrow",
                &[],
                Some(body),
                idempotency_key.map(|key| ("Idempotency-Key", key)),
            )
            .await?;
        Ok(LoanResult::from_json(&value))
    }

    /// Kembalikan buku via QR verifikasi anggota.
    pub async fn return_books(
        &self,
        verification_payload: &str,
        member_identifier: &str,
        book_ids: &[i64],
        idempotency_key: Option<&str>,
    ) -> Result<ReturnResult, ApiError> {
        let body = json!({
            "verification_payload": verification_payload,
            "member_identifier": member_identifier,
            "book_ids": book_ids,
        });
        let value = self
            .send(
                Method::POST,
                "api/kiosk/loans/return",
                &[],
                Some(body),
                idempotency_key.map(|key| ("Idempotency-Key", key)),
            )
            .await?;
        Ok(ReturnResult::from_json(&value))
    }

    /// Registrasi anggota baru; mengembalikan QR penautan akun Google.
    pub async fn store_member(
        &self,
        name: &str,
        email: &str,
        whatsapp: &str,
        address: &str,
    ) -> Result<MemberClaim, ApiError> {
        let body = json!({
            "name": name,
            "email": email,
            "whatsapp": whatsapp,
            "address": address,
        });
        let value = self
            .send(Method::POST, "api/kiosk/members", &[], Some(body), None)
            .await?;
        Ok(MemberClaim::from_json(
            value.get("claim").unwrap_or(&Value::Null),
        ))
    }

    /// Status claim registrasi perangkat ini, untuk polling.
    pub async fn member_registration_status(&self) -> Result<Option<MemberClaim>, ApiError> {
        let value = self
            .send(Method::GET, "api/kiosk/members/status", &[], None, None)
            .await?;
        Ok(match value.get("claim") {
            Some(Value::Object(_)) => Some(MemberClaim::from_status_json(
                value.get("claim").unwrap_or(&Value::Null),
            )),
            _ => None,
        })
    }

    /// Batalkan claim registrasi aktif perangkat ini.
    pub async fn cancel_member_registration(&self) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "api/kiosk/members/cancel",
            &[],
            Some(Value::Object(Map::new())),
            None,
        )
        .await?;
        Ok(())
    }

    /// Cari anggota berdasarkan NIM / email / nomor HP.
    pub async fn find_member(
        &self,
        identifier: &str,
    ) -> Result<Option<KioskMemberPreview>, ApiError> {
        let value = self
            .send(
                Method::GET,
                "api/kiosk/members/find",
                &[("identifier", identifier.to_string())],
                None,
                None,
            )
            .await?;
        Ok(match value.get("member") {
            Some(Value::Object(_)) => Some(KioskMemberPreview::from_json(
                value.get("member").unwrap_or(&Value::Null),
            )),
            _ => None,
        })
    }
}
