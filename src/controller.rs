//! State pusat: menjalankan operasi API di runtime Tokio dan mengirim
//! hasilnya kembali ke UI lewat channel.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::api::KioskApi;
use crate::config::AppConfig;
use crate::state::{SearchTarget, UiMsg, UiSender};

pub struct Controller {
    pub config: AppConfig,
    pub api: KioskApi,
    runtime: Handle,
    tx: UiSender,
    checking: Arc<AtomicBool>,
}

impl Controller {
    pub fn new(config: AppConfig, runtime: Handle) -> (Self, Receiver<UiMsg>) {
        let api = KioskApi::new(&config);
        let (tx, rx) = mpsc::channel();
        (
            Self {
                config,
                api,
                runtime,
                tx,
                checking: Arc::new(AtomicBool::new(false)),
            },
            rx,
        )
    }

    fn spawn<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        self.runtime.spawn(future);
    }

    /// Ambil data bootstrap saat aplikasi dibuka.
    pub fn initialize(&self) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.bootstrap().await;
            let _ = tx.send(UiMsg::InitialBootstrap(result));
        });
    }

    /// Perbarui data bootstrap tanpa mengganggu alur pengguna.
    pub fn refresh_quietly(&self) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.bootstrap().await;
            let _ = tx.send(UiMsg::RefreshBootstrap(result));
        });
    }

    /// Pantau koneksi setiap 15 detik dengan memakai ulang endpoint bootstrap.
    pub fn start_connection_watch(&self) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        let checking = Arc::clone(&self.checking);
        self.spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(15));
            interval.tick().await; // tick pertama langsung lewat; ukur setelah 15 detik.
            loop {
                interval.tick().await;
                // Bila pemeriksaan sebelumnya masih berjalan, lewati siklus ini.
                if checking.swap(true, Ordering::SeqCst) {
                    continue;
                }
                let result = api.bootstrap().await;
                checking.store(false, Ordering::SeqCst);
                if tx.send(UiMsg::ConnectionCheck(result)).is_err() {
                    break;
                }
            }
        });
    }

    #[allow(dead_code)]
    pub fn check_connection(&self) {
        if self.checking.swap(true, Ordering::SeqCst) {
            return;
        }
        let api = self.api.clone();
        let tx = self.tx.clone();
        let checking = Arc::clone(&self.checking);
        self.spawn(async move {
            let result = api.bootstrap().await;
            checking.store(false, Ordering::SeqCst);
            let _ = tx.send(UiMsg::ConnectionCheck(result));
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_visit(
        &self,
        name: String,
        visitor_type: String,
        purpose: String,
        identity_number: Option<String>,
        institution: Option<String>,
        phone: Option<String>,
        notes: Option<String>,
    ) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api
                .store_visit(
                    &name,
                    &visitor_type,
                    &purpose,
                    identity_number.as_deref(),
                    institution.as_deref(),
                    phone.as_deref(),
                    notes.as_deref(),
                )
                .await;
            let _ = tx.send(UiMsg::Visit(result));
        });
    }

    pub fn record_member_visit(&self, verification_payload: String, purpose: String) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api
                .store_member_visit(&verification_payload, Some(&purpose))
                .await;
            let _ = tx.send(UiMsg::MemberVisit(result));
        });
    }

    pub fn search_books(
        &self,
        target: SearchTarget,
        query: String,
        mode: String,
        member_identifier: Option<String>,
    ) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api
                .search_books(&query, &mode, member_identifier.as_deref())
                .await;
            let _ = tx.send(UiMsg::Search(target, result));
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn borrow(
        &self,
        verification_payload: String,
        member_identifier: String,
        book_ids: Vec<i64>,
        idempotency_key: String,
    ) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api
                .borrow(
                    &verification_payload,
                    &member_identifier,
                    &book_ids,
                    Some(&idempotency_key),
                )
                .await;
            let _ = tx.send(UiMsg::Borrow(result));
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn return_books(
        &self,
        verification_payload: String,
        member_identifier: String,
        book_ids: Vec<i64>,
        idempotency_key: String,
    ) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api
                .return_books(
                    &verification_payload,
                    &member_identifier,
                    &book_ids,
                    Some(&idempotency_key),
                )
                .await;
            let _ = tx.send(UiMsg::Return(result));
        });
    }

    pub fn register_member(&self, name: String, email: String, whatsapp: String, address: String) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.store_member(&name, &email, &whatsapp, &address).await;
            let _ = tx.send(UiMsg::Register(result));
        });
    }

    pub fn member_registration_status(&self) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.member_registration_status().await;
            let _ = tx.send(UiMsg::ClaimStatus(result));
        });
    }

    pub fn cancel_member_registration(&self) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.cancel_member_registration().await;
            let _ = tx.send(UiMsg::CancelClaim(result));
        });
    }

    #[allow(dead_code)]
    pub fn find_member(&self, identifier: String) {
        let api = self.api.clone();
        let tx = self.tx.clone();
        self.spawn(async move {
            let result = api.find_member(&identifier).await;
            let _ = tx.send(UiMsg::FindMember(result));
        });
    }
}
