//! Menjaga satu `Idempotency-Key` untuk satu maksud transaksi tulis.

use uuid::Uuid;

#[derive(Debug, Default)]
pub struct IdempotencyKey {
    key: Option<String>,
    basis: Option<String>,
}

impl IdempotencyKey {
    /// Key stabil untuk `basis` yang sama; basis berbeda memulai transaksi baru.
    pub fn for_basis(&mut self, basis: &str) -> String {
        if self.key.is_none() || self.basis.as_deref() != Some(basis) {
            self.key = Some(Uuid::new_v4().to_string());
            self.basis = Some(basis.to_string());
        }
        self.key.clone().unwrap_or_default()
    }

    /// Buang key aktif; panggil setelah transaksi berhasil.
    pub fn clear(&mut self) {
        self.key = None;
        self.basis = None;
    }
}

#[cfg(test)]
mod tests {
    use super::IdempotencyKey;

    #[test]
    fn key_stabil_until_basis_changes() {
        let mut key = IdempotencyKey::default();
        let first = key.for_basis("borrow|210170001|42,43");
        let retry = key.for_basis("borrow|210170001|42,43");
        assert_eq!(first, retry, "retry harus memakai key yang sama");

        let other = key.for_basis("borrow|210170001|44");
        assert_ne!(first, other, "basis berbeda harus memulai transaksi baru");

        key.clear();
        let after_clear = key.for_basis("borrow|210170001|42,43");
        assert_ne!(first, after_clear);
    }
}
