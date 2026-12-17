//! Kesalahan API kiosk yang membawa pesan siap tampil.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ApiError {
    pub message: String,
    pub status_code: Option<u16>,
    pub errors: HashMap<String, Vec<String>>,
    /// Benar bila gagal karena jaringan, bukan karena server menolak request.
    pub is_connection_error: bool,
}

impl ApiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            status_code: None,
            errors: HashMap::new(),
            is_connection_error: false,
        }
    }

    pub fn connection(message: impl Into<String>) -> Self {
        Self {
            is_connection_error: true,
            ..Self::new(message)
        }
    }

    pub fn is_validation(&self) -> bool {
        self.status_code == Some(422)
    }

    /// Pesan validasi pertama bila ada; lebih informatif untuk pengguna.
    pub fn best_message(&self) -> String {
        for values in self.errors.values() {
            if let Some(first) = values.first() {
                return first.clone();
            }
        }
        self.message.clone()
    }

    pub fn field_error(&self, field: &str) -> Option<String> {
        self.errors
            .get(field)
            .and_then(|values| values.first())
            .cloned()
    }

    /// Pesan untuk transaksi tulis: retry setelah galat koneksi aman karena
    /// memakai `Idempotency-Key` yang sama.
    pub fn transaction_message(&self, action_label: &str) -> String {
        if !self.is_connection_error {
            return self.best_message();
        }
        format!(
            "{} {} belum dapat dipastikan tersimpan. Tekan tombol sekali lagi \
             untuk mencoba ulang dengan aman — permintaan tidak akan tercatat ganda.",
            self.best_message(),
            action_label
        )
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ApiError({:?}): {}",
            self.status_code,
            self.best_message()
        )
    }
}

impl std::error::Error for ApiError {}
