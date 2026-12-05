use crate::loader::LayoutRegistry;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardLayoutList, LoadKeyboardLayoutW, HKL, KLF_ACTIVATE,
    VK_CAPITAL,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
};

pub const EN_US_KLID: &str = "00000409";

/// تبدیل HKL ویندوز به رشته ۸ کاراکتری استاندارد KLID (مثلاً "00000429")
fn hkl_to_klid(hkl: HKL) -> String {
    let lang_id = (hkl.0 as usize) & 0xFFFF;
    format!("{:08x}", lang_id)
}

/// خواندن لیست تمام زبان‌های کیبورد نصب‌شده روی ویندوز (Zero-Config)
pub fn get_installed_klids() -> Vec<String> {
    unsafe {
        let count = GetKeyboardLayoutList(None);
        if count <= 0 {
            return Vec::new();
        }

        let mut list = vec![HKL::default(); count as usize];
        let filled = GetKeyboardLayoutList(Some(&mut list));
        if filled <= 0 {
            return Vec::new();
        }

        list.truncate(filled as usize);
        list.into_iter().map(hkl_to_klid).collect()
    }
}

/// تشخیص خودکار اولین زبان پشتیبانی‌شده از میان زبان‌های نصب‌شده روی ویندوز
pub fn detect_default_language(registry: &LayoutRegistry) -> Option<String> {
    for klid in get_installed_klids() {
        if let Some(layout) = registry.get_by_klid(&klid) {
            return Some(layout.code.clone());
        }
    }
    None
}

/// خواندن KLID زبان فعلی پنجره فعال (کاربردی برای زبان‌های لاتین مثل fr و de)
pub fn get_active_window_klid() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }

        let thread_id = GetWindowThreadProcessId(hwnd, None);
        if thread_id == 0 {
            return None;
        }

        let hkl = GetKeyboardLayout(thread_id);
        if hkl.0.is_null() {
            return None;
        }

        Some(hkl_to_klid(hkl))
    }
}

/// بررسی روشن یا خاموش بودن کلید CapsLock
pub fn is_caps_lock_on() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL.0 as i32) & 1) != 0 }
}

/// تغییر مستقیم زبان کیبورد پنجره فعال از طریق هسته ویندوز (بدون شبیه‌سازی Alt+Shift)
pub fn set_active_window_language(klid: &str) -> Result<(), String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return Err("No active foreground window found".to_string());
        }

        let wide: Vec<u16> = klid.encode_utf16().chain(std::iter::once(0)).collect();
        let hkl = LoadKeyboardLayoutW(PCWSTR::from_raw(wide.as_ptr()), KLF_ACTIVATE)
            .map_err(|e| format!("LoadKeyboardLayoutW failed for '{klid}': {e}"))?;

        PostMessageW(
            hwnd,
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(hkl.0 as isize),
        )
        .map_err(|e| format!("PostMessageW failed: {e}"))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_installed_klids_not_empty() {
        let klids = get_installed_klids();
        println!("Installed KLIDs: {:?}", klids);
        assert!(
            !klids.is_empty(),
            "Windows must report at least one keyboard layout"
        );
        for klid in &klids {
            assert_eq!(klid.len(), 8);
        }
    }

    #[test]
    fn test_detect_default_language_zero_config() {
        let registry = LayoutRegistry::load_all().unwrap();
        let detected = detect_default_language(&registry);
        println!("Zero-Config detected language: {:?}", detected);
        // روی سیستمی که فارسی یا یکی از ۸ زبان نصب باشد، کد زبان را برمی‌گرداند
    }

    #[test]
    fn test_active_window_klid_and_caps_lock() {
        let active = get_active_window_klid();
        let caps = is_caps_lock_on();
        println!("Active window KLID: {:?}, CapsLock: {}", active, caps);
    }
}