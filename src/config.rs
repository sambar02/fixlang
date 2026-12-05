use crate::loader::LayoutRegistry;
use crate::models::AppConfig;
use crate::win_lang;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const STARTUP_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "FixLang";

/// مسیر استاندارد فایل تنظیمات در AppData\Roaming\FixLang\config.json
pub fn config_file_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .or_else(|_| std::env::current_dir())
        .map_err(|e| format!("Failed to resolve config directory: {e}"))?;

    Ok(base.join("FixLang").join("config.json"))
}

/// بارگذاری تنظیمات از یک مسیر مشخص؛ در صورت نبود فایل، تنظیمات پیش‌فرض را می‌سازد و ذخیره می‌کند
pub fn load_or_create_at(path: &Path, registry: &LayoutRegistry) -> Result<AppConfig, String> {
    if path.exists() {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config file '{}': {e}", path.display()))?;
        let mut cfg: AppConfig = serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse config JSON: {e}"))?;

        // اطمینان از معتبر بودن زبان فعال
        if registry.get(&cfg.active_language).is_none() {
            cfg.active_language = win_lang::detect_default_language(registry)
                .unwrap_or_else(|| "fa".to_string());
        }
        return Ok(cfg);
    }

    let mut cfg = AppConfig::default();
    if let Some(detected) = win_lang::detect_default_language(registry) {
        cfg.active_language = detected;
    }

    save_at(path, &cfg)?;
    Ok(cfg)
}

/// ذخیره تنظیمات در مسیر مشخص (با ساخت خودکار پوشه در صورت نیاز)
pub fn save_at(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory '{}': {e}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(path, json)
        .map_err(|e| format!("Failed to write config file '{}': {e}", path.display()))?;

    Ok(())
}

/// بارگذاری تنظیمات از مسیر پیش‌فرض AppData
pub fn load_config(registry: &LayoutRegistry) -> Result<AppConfig, String> {
    let path = config_file_path()?;
    load_or_create_at(&path, registry)
}

/// ذخیره تنظیمات در مسیر پیش‌فرض AppData
pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path()?;
    save_at(&path, cfg)
}

/// باز کردن فایل config.json در ویرایشگر پیش‌فرض ویندوز (برای گزینه منوی Tray)
pub fn open_config_in_editor() -> Result<(), String> {
    let path = config_file_path()?;
    Command::new("cmd")
        .args(["/C", "start", "", &path.to_string_lossy()])
        .spawn()
        .map_err(|e| format!("Failed to open config file: {e}"))?;
    Ok(())
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// فعال یا غیرفعال کردن اجرای خودکار برنامه با ویندوز در رجیستری
pub fn set_run_at_startup(enable: bool) -> Result<(), String> {
    let subkey_wide = to_wide_null(STARTUP_SUBKEY);
    let name_wide = to_wide_null(STARTUP_VALUE_NAME);
    let mut hkey = HKEY::default();

    unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Failed to open Startup registry key: {e}"))?;

        let result = if enable {
            let exe_path = std::env::current_exe()
                .map_err(|e| format!("Failed to get current exe path: {e}"))?;
            let quoted = format!("\"{}\"", exe_path.to_string_lossy());
            let value_wide = to_wide_null(&quoted);
            let value_bytes = std::slice::from_raw_parts(
                value_wide.as_ptr() as *const u8,
                value_wide.len() * 2,
            );

            RegSetValueExW(
                hkey,
                PCWSTR(name_wide.as_ptr()),
                0,
                REG_SZ,
                Some(value_bytes),
            )
            .ok()
            .map_err(|e| format!("Failed to write Startup registry value: {e}"))
        } else {
            let err = RegDeleteValueW(hkey, PCWSTR(name_wide.as_ptr()));
            if err == ERROR_FILE_NOT_FOUND || err.is_ok() {
                Ok(())
            } else {
                Err(format!("Failed to delete Startup registry value: {:?}", err))
            }
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

/// بررسی اینکه آیا کلید Startup در رجیستری فعال است یا خیر
pub fn is_run_at_startup_enabled() -> bool {
    let subkey_wide = to_wide_null(STARTUP_SUBKEY);
    let name_wide = to_wide_null(STARTUP_VALUE_NAME);
    let mut hkey = HKEY::default();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }

        let exists = RegQueryValueExW(
            hkey,
            PCWSTR(name_wide.as_ptr()),
            None,
            None,
            None,
            None,
        )
        .is_ok();

        let _ = RegCloseKey(hkey);
        exists
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_create_edit_and_reload() {
        let registry = LayoutRegistry::load_all().unwrap();
        let temp_dir = std::env::temp_dir().join("fixlang_test_config");
        let temp_file = temp_dir.join("config.json");
        let _ = fs::remove_file(&temp_file);

        // ۱. ساخت اولیه خودکار با Zero-Config
        let mut cfg = load_or_create_at(&temp_file, &registry).expect("Should create default config");
        assert!(temp_file.exists());
        assert_eq!(cfg.hotkeys.layout_smart, "Alt+Q");
        assert_eq!(cfg.hotkeys.translit_smart, "Alt+W");

        // ۲. ویرایش و ذخیره مجدد
        cfg.active_language = "ru".to_string();
        cfg.online_translit = false;
        save_at(&temp_file, &cfg).expect("Should save modified config");

        // ۳. بارگذاری مجدد و بررسی حفظ تغییرات
        let reloaded = load_or_create_at(&temp_file, &registry).expect("Should reload config");
        assert_eq!(reloaded.active_language, "ru");
        assert!(!reloaded.online_translit);

        // پاک‌سازی فایل موقت تست
        let _ = fs::remove_file(&temp_file);
        let _ = fs::remove_dir(&temp_dir);
    }

    #[test]
    fn test_startup_registry_query() {
        // فقط بررسی خواندن بدون خطا از رجیستری ویندوز
        let _enabled = is_run_at_startup_enabled();
    }
}