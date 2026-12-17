# Ruang Baca Kiosk (Rust, Windows Desktop)

Aplikasi kiosk mandiri **Ruang Baca Teknik Informatika** untuk Windows, ditulis
dalam **Rust** dengan **egui/eframe**. Aplikasi ini adalah **klien tipis**:
seluruh logika bisnis, data anggota, dan basis data berada di layanan API
Laravel yang terpisah (`/api/kiosk/*`). Kiosk tidak menyimpan data apa pun
selain konfigurasi perangkat.

> Implementasi sebelumnya berbasis Flutter masih tersimpan di riwayat git.
> Versi Rust memakai kontrak API yang sama persis, sehingga backend tidak perlu
> diubah.

---

## 1. Layanan yang tersedia

| Layanan | Pintasan | Alur |
| --- | --- | --- |
| Buku Tamu | `Alt+1` | Anggota: scan Member Key → tercatat. Umum: isi identitas → pilih jenis pengunjung & keperluan → kirim |
| Daftar Anggota | `Alt+2` | Isi identitas → kirim → **tunjukkan QR** ke ponsel |
| Pinjam Buku | `Alt+3` | Masukkan identitas anggota → cari & pilih buku → **scan Member Key** |
| Kembalikan Buku | `Alt+4` | Masukkan identitas anggota → pilih buku aktif → **scan Member Key** |

`Esc` kembali ke layar utama. Pintasan **wajib memakai Alt** agar mengetik
angka `1`–`4` di kolom isian tidak berpindah menu (termasuk Numpad).

Notifikasi hasil aksi memakai toast yang hilang sendiri setelah 5 detik dan
tidak menangkap sentuhan. Galat tetap ditampilkan sebagai banner di dalam form.

Pencarian buku memakai endpoint global yang sama dengan situs web: ranking
relevansi dan koreksi ejaan senyap dikerjakan server. Kiosk sengaja tidak
menampilkan saran kata kunci atau pemberitahuan koreksi.

---

## 2. Kebutuhan sistem

- Windows 10/11 64-bit
- Rust 1.96+ (edition 2024) untuk membangun dari sumber
- Untuk menjalankan `.exe`, tidak perlu runtime tambahan (Rust menautkan secara
  statis ke CRT)

Dependensi utama: `eframe`/`egui` 0.37 (UI), `reqwest` + `tokio` (HTTP async),
`serde_json` (pemetaan respons mixed snake_case/camelCase), `qrcode` (render QR
penautan), `rqrr` + `nokhwa` (dekode QR webcam), `windows` (exit guard).

---

## 3. Konfigurasi

Prioritas (tertinggi menimpa yang di bawah):

1. Variabel lingkungan: `KIOSK_BASE_URL`, `KIOSK_API_KEY`,
   `KIOSK_DEVICE_TOKEN`, `KIOSK_DEVICE_NAME`
2. Berkas di samping executable: `config\kiosk.json`, lalu `kiosk.json`
3. Nilai bawaan yang dikompilasi dari `assets/kiosk.json`

Contoh: `config/kiosk.example.json`.

```json
{
  "baseUrl": "https://ruangbacainformatika.unimal.ac.id",
  "apiKey": "rbk_GANTI_DENGAN_API_KEY_DARI_SERVER",
  "deviceToken": "",
  "deviceName": "Ruang Baca Informatika",
  "idleTimeoutSeconds": 90,
  "kioskMode": true,
  "enableWebcamScanner": true,
  "requestTimeoutSeconds": 25
}
```

| Kunci | Arti |
| --- | --- |
| `baseUrl` | URL dasar server Laravel (tanpa `/api`) |
| `apiKey` | API key kiosk permanen dari `php artisan kiosk:api-key generate` |
| `deviceToken` | Opsional; hanya untuk memantau status penautan akun Google |
| `deviceName` | Nama perangkat di dashboard admin |
| `idleTimeoutSeconds` | Detik tanpa aktivitas sebelum kembali ke layar utama (15–3600) |
| `kioskMode` | Fullscreen + always-on-top + menahan tombol tutup |
| `enableWebcamScanner` | Aktifkan opsi kamera di dialog scan QR |
| `requestTimeoutSeconds` | Batas waktu HTTP (5–120) |

API key permanen dipakai lewat header `X-Kiosk-Api-Key`. `X-Kiosk-Device-Token`
opsional ikut dikirim bila diisi. Permintaan tetap tunduk pada allowlist jaringan
di server.

### Keluar dari mode kiosk

Klik X / Alt+F4 **tidak** langsung mematikan aplikasi. Dialog konfirmasi muncul,
dan keluar baru dijalankan setelah mengetik **`KELUAR`**. Cara lain membuka
dialog: **tekan lama logo 3 detik** di panel menu. `Esc` hanya kembali ke layar
utama.

Penjagaan dipasang lewat subclass `WNDPROC` Win32 yang menelan `WM_CLOSE`.
Task Manager tetap dapat menghentikan proses — untuk itu perlu kebijakan
kiosk mode Windows / akun terbatas.

---

## 4. Membangun & menjalankan

```bash
# debug
cargo run

# rilis
cargo build --release
target\release\ruangbaca_kiosk.exe

# pemeriksaan
cargo fmt --all -- --check
cargo clippy --all-targets
cargo test
```

Deploy ke mesin kiosk (menyalin exe tanpa menimpa `config/`):

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File tool\deploy.ps1
```

Folder instalasi: `E:\ruangbaca\kiosk-dist` (berisi exe + `config/kiosk.json`).
Verifikasi deploy membandingkan SHA-256 `ruangbaca_kiosk.exe` hasil build dan di
dist.

---

## 5. Arsitektur kode

```
src/
├── main.rs              # entrypoint, runtime Tokio, NativeOptions
├── config.rs            # pemuatan konfigurasi (env > file > default)
├── models.rs            # pemetaan respons API yang toleran terhadap casing
├── api/
│   ├── client.rs        # KioskApi: semua endpoint /api/kiosk/*
│   ├── error.rs         # ApiError + pesan transaksi (idempoten)
│   └── idempotency.rs   # kunci idempotensi stabil per transaksi
├── controller.rs        # menjalankan operasi API async, kirim hasil via channel
├── state.rs             # state UI + enum pesan UiMsg
├── qr.rs                # render QR penautan dari linkUrl
├── webcam.rs            # kamera (nokhwa) + dekode QR lokal (rqrr)
├── platform/windows.rs  # exit guard Win32
└── ui/
    ├── app.rs           # eframe::App (logic + render), shortcut, idle, toast
    ├── theme.rs         # palet & font
    ├── widgets.rs       # kartu, banner, tombol, logo, toast
    ├── dialogs.rs       # Member Key, pemilih buku, klaim QR, konfirmasi keluar
    └── views.rs         # menu, layar utama, empat formulir layanan
```

Alur async: setiap aksi dip spawn di runtime Tokio, hasilnya dikirim lewat
`std::sync::mpsc` ke `KioskApp::logic`, lalu state UI diperbarui di frame
berikutnya. UI tidak pernah memblokir thread utama.

Perilaku penting yang dipertahankan dari versi Flutter:

- **Offline**: pengecekan tiap 15 detik lewat `GET /api/kiosk/bootstrap`.
  Galat jaringan → banner permanen + tombol aksi dinonaktifkan; pulih sendiri.
  Galat 401/403 tidak dianggap offline.
- **Idempotensi**: pinjam/kembali memakai `Idempotency-Key` stabil untuk basis
  (identitas + daftar buku terurut). Retry setelah putus koneksi aman.
- **Klaim registrasi**: hitung mundur lokal adalah sumber kebenaran; polling
  status tiap 3 detik hanya bila `deviceToken` tersedia.
- **Deteksi QR**: scanner HID/USB (teks + Enter) dan webcam (dekode lokal;
  gambar tidak pernah dikirim ke server).

---

## 6. Integrasi API

Spesifikasi lengkap ada di repo backend:
`ruangbacainformatika/docs/kiosk-api-spec.md`.

Endpoint yang dipakai: `bootstrap`, `visits`, `visits/member`, `books/search`,
`loans/borrow`, `loans/return`, `members`, `members/status`, `members/cancel`,
`members/find`. Semua lewat base URL + `/api/kiosk/...`.

Server mencampur `snake_case` dan `camelCase`; pemetaan ada di `src/models.rs`
dan sengaja eksplisit — jangan mengandalkan konversi otomatis.

---

## 7. Versi & rilis

`version.txt` dan `CHANGELOG.md` dikelola otomatis oleh release-please lewat
Conventional Commits. Workflow:

| Workflow | Isi |
| --- | --- |
| `ci` | `cargo fmt --check`, `cargo clippy`, `cargo test` |
| `build` | `cargo build --release` + verifikasi exe + artefak Actions |
| `commitlint` | Validasi pesan commit |
| `release-please` | Versi, tag, rilis, dan zip Windows |
| `release-assets` | Fallback manual lampiran zip |

Zip rilis hanya berisi `ruangbaca_kiosk.exe`, sehingga tidak menimpa
`config/kiosk.json` milik mesin.
