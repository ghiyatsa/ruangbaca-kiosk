//! Menahan WM_CLOSE pada jendela kiosk Windows.
//!
//! eframe/winit menutup jendela begitu WM_CLOSE diterima. Kita memasang
//! subclass window procedure setelah jendela muncul: WM_CLOSE ditelan dan
//! diteruskan ke UI sebagai permintaan membuka dialog konfirmasi. Setelah
//! pengguna mengetik `KELUAR`, subclass dilepas lalu WM_CLOSE diposting ulang.

use std::ffi::OsStr;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, FindWindowW, GWLP_WNDPROC, GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW,
    WM_CLOSE, WNDPROC,
};
use windows::core::PCWSTR;

static CLOSE_REQUESTED: AtomicBool = AtomicBool::new(false);
static GUARD_ENABLED: AtomicBool = AtomicBool::new(false);
static ORIGINAL_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static WINDOW_HANDLE: AtomicUsize = AtomicUsize::new(0);

/// Pasang penjagaan setelah jendela dengan judul `title` muncul.
pub fn install_close_guard(title: &str) {
    GUARD_ENABLED.store(true, Ordering::Relaxed);
    let wide: Vec<u16> = OsStr::new(title).encode_wide().chain(once(0)).collect();
    let title = title.to_string();

    thread::spawn(move || {
        let mut hwnd = HWND(std::ptr::null_mut());
        for _ in 0..300 {
            hwnd =
                unsafe { FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) }.unwrap_or_default();
            if !hwnd.0.is_null() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }

        if hwnd.0.is_null() {
            log::warn!(
                "Jendela kiosk '{}' tidak ditemukan; guard tidak dipasang.",
                title
            );
            return;
        }

        let original = unsafe { GetWindowLongPtrW(hwnd, GWLP_WNDPROC) };
        if original == 0 {
            log::warn!("Gagal membaca window procedure; guard tidak dipasang.");
            return;
        }

        ORIGINAL_WNDPROC.store(original, Ordering::Relaxed);
        WINDOW_HANDLE.store(hwnd.0 as usize, Ordering::Relaxed);

        let result = unsafe {
            SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                subclass_proc as *const () as usize as isize,
            )
        };
        if result == 0 {
            log::warn!("Gagal memasang window procedure; guard tidak dipasang.");
        } else {
            log::info!("Kiosk exit guard aktif pada jendela '{}'.", title);
        }
    });
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_CLOSE && GUARD_ENABLED.load(Ordering::Relaxed) {
        CLOSE_REQUESTED.store(true, Ordering::Relaxed);
        return LRESULT(0);
    }

    let original = ORIGINAL_WNDPROC.load(Ordering::Relaxed);
    if original == 0 {
        return LRESULT(0);
    }
    let previous: WNDPROC = Some(unsafe {
        std::mem::transmute::<isize, unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>(
            original,
        )
    });
    unsafe { CallWindowProcW(previous, hwnd, message, wparam, lparam) }
}

/// Ambil permintaan tutup yang tertahan (dibaca UI tiap frame).
pub fn take_close_request() -> bool {
    CLOSE_REQUESTED.swap(false, Ordering::Relaxed)
}

/// Lepas guard lalu tutup jendela sungguhan.
pub fn request_exit() {
    GUARD_ENABLED.store(false, Ordering::Relaxed);

    let handle = WINDOW_HANDLE.load(Ordering::Relaxed);
    let original = ORIGINAL_WNDPROC.load(Ordering::Relaxed);
    if handle != 0 && original != 0 {
        let hwnd = HWND(handle as *mut core::ffi::c_void);
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, original);
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}
