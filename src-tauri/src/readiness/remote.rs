//! The system checks (ADR-034 § 6): a remote desktop session on the console and Windows
//! Update's pending reboot. Win32 in `keystroke.rs`'s style, stubs off Windows; the tests inject
//! the values and never open a remote session.

/// Is this process in a remote desktop session (`GetSystemMetrics(SM_REMOTESESSION)`)?
#[cfg(windows)]
pub fn is_remote_session() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const SM_REMOTESESSION: i32 = 0x1000;
    // SAFETY: reads one system metric; nothing is written or sent.
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}

#[cfg(not(windows))]
pub fn is_remote_session() -> bool {
    false
}

/// Windows Update's pending-reboot flag: the key exists. `None` when it cannot be read.
#[cfg(windows)]
pub fn reboot_pending() -> Option<bool> {
    use std::ffi::c_void;
    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            key: *mut c_void,
            sub: *const u16,
            options: u32,
            access: u32,
            out: *mut *mut c_void,
        ) -> i32;
        fn RegCloseKey(key: *mut c_void) -> i32;
    }
    const KEY_READ: u32 = 0x2_0019;
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    let hklm = (0x8000_0002u32 as i32) as isize as *mut c_void;
    let sub =
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update\\RebootRequired";
    let path: Vec<u16> = sub.encode_utf16().chain([0]).collect();
    let mut key = std::ptr::null_mut();
    // SAFETY: opens one key for reading and closes it; the path is NUL-terminated; nothing is written.
    let status = unsafe { RegOpenKeyExW(hklm, path.as_ptr(), 0, KEY_READ, &mut key) };
    match status {
        0 => {
            // SAFETY: the handle was opened by the call above.
            unsafe { RegCloseKey(key) };
            Some(true)
        }
        ERROR_FILE_NOT_FOUND => Some(false),
        _ => None,
    }
}

#[cfg(not(windows))]
pub fn reboot_pending() -> Option<bool> {
    None
}
