use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// قوانین پس‌پردازش اختصاصی هر زبان (مثل یکدست‌سازی فارسی یا سیگمای پایانی یونانی)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PostRule {
    Replace { from: String, to: String },
    GreekFinalSigma,
}

/// ساختار کامل داده‌های هر زبان که از فایل‌های JSON در پوشه layouts/ خوانده می‌شود
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageLayout {
    /// کد دوحرفی زبان (مثلاً "fa", "ar", "ru")
    pub code: String,
    /// نام نمایشی زبان در منوی Tray
    pub name: String,
    /// شناسه چیدمان کیبورد ویندوز (مثلاً "00000429" برای فارسی)
    pub klid: String,
    /// کد سرویس Google Input Tools (برای زبان‌های لاتین مثل fr/de برابر None است)
    #[serde(default)]
    pub google_itc: Option<String>,
    /// آیا زبان لاتین است؟ (true برای فرانسوی AZERTY و آلمانی QWERTZ)
    #[serde(default)]
    pub is_latin: bool,
    /// مدیریت هوشمند CapsLock برای زبان‌هایی مثل عبری که حروف بزرگ ندارند
    #[serde(default)]
    pub ignore_caps_lock: bool,
    /// نگاشت کلیدهای عادی (انگلیسی -> زبان هدف)
    pub normal_map: HashMap<char, String>,
    /// نگاشت کلیدهای Shiftدار (انگلیسی -> زبان هدف)
    #[serde(default)]
    pub shift_map: HashMap<char, String>,
    /// کلیدهای چندکاراکتری (مثل "b" -> "لا" در عربی)
    #[serde(default)]
    pub ligatures: HashMap<String, String>,
    /// قوانین پس‌پردازش پس از تبدیل
    #[serde(default)]
    pub post_rules: Vec<PostRule>,
    /// نگاشت آفلاین آوایی (لاتین/فینگلیش/عربیز -> زبان هدف)
    #[serde(default)]
    pub translit_to_target: HashMap<String, String>,
    /// نگاشت آفلاین آوایی معکوس (زبان هدف -> لاتین)
    #[serde(default)]
    pub translit_to_latin: HashMap<String, String>,
}

/// حالت‌های چهارگانه تبدیل متن
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversionMode {
    /// اصلاح کیبورد (هوشمند: کل متن + تغییر خودکار زبان سیستم)
    LayoutSmart,
    /// اصلاح کیبورد (دستی: فقط متن انتخاب‌شده، بدون تغییر زبان سیستم)
    LayoutSelection,
    LayoutLastWord,
    /// تبدیل آوایی هیبریدی (هوشمند: کل متن + تغییر خودکار زبان سیستم)
    TranslitSmart,
    /// تبدیل آوایی هیبریدی (دستی: فقط متن انتخاب‌شده، بدون تغییر زبان سیستم)
    TranslitSelection,
}

impl ConversionMode {
    /// آیا این حالت هوشمند است؟ (برای تصمیم‌گیری در مورد Ctrl+A و تغییر زبان سیستم)
    pub fn is_smart(self) -> bool {
        matches!(self, Self::LayoutSmart | Self::LayoutLastWord | Self::TranslitSmart)
    }

    /// آیا این حالت مربوط به تبدیل آوایی است؟
    pub fn is_last_word(self) -> bool {
        matches!(self, Self::LayoutLastWord)
    }

    pub fn is_translit(self) -> bool {
        matches!(self, Self::TranslitSmart | Self::TranslitSelection)
    }
}

/// جهت نهایی تشخیص‌داده‌شده برای تبدیل
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionDirection {
    ToTarget,
    ToEnglish,
}

/// تنظیمات کلیدهای میانبر (قابل ویرایش در config.json)
fn default_layout_last_word() -> String {
    "Shift+Alt+Q".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotkeyConfig {
    pub layout_smart: String,
    pub layout_selection: String,
    #[serde(default = "default_layout_last_word")]
    pub layout_last_word: String,
    pub translit_smart: String,
    pub translit_selection: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            layout_smart: "Alt+Q".to_string(),
            layout_selection: "Ctrl+Alt+Q".to_string(),
            layout_last_word: default_layout_last_word(),
            translit_smart: "Alt+W".to_string(),
            translit_selection: "Ctrl+Alt+W".to_string(),
        }
    }
}

/// تنظیمات کلی برنامه که در AppData\FixLang\config.json ذخیره می‌شود
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub active_language: String,
    pub auto_switch_language: bool,
    pub online_translit: bool,
    pub show_notifications: bool,
    pub run_at_startup: bool,
    pub hotkeys: HotkeyConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_language: "fa".to_string(),
            auto_switch_language: true,
            online_translit: true,
            show_notifications: true,
            run_at_startup: false,
            hotkeys: HotkeyConfig::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_config_json_roundtrip() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string_pretty(&cfg).expect("Failed to serialize AppConfig");
        let parsed: AppConfig =
            serde_json::from_str(&json).expect("Failed to deserialize AppConfig");
        assert_eq!(cfg, parsed);
        assert_eq!(parsed.hotkeys.layout_smart, "Alt+Q");
    }

    #[test]
    fn test_language_layout_deserialization() {
        let sample_json = r#"{
            "code": "ar",
            "name": "Arabic (العربية)",
            "klid": "00000401",
            "google_itc": "ar-t-i0-und",
            "is_latin": false,
            "normal_map": { "a": "ش", "s": "س" },
            "shift_map": { "A": "ِ" },
            "ligatures": { "b": "لا" },
            "post_rules": [
                { "type": "replace", "from": "ي", "to": "ی" },
                { "type": "greek_final_sigma" }
            ],
            "translit_to_target": { "3": "ع", "7": "ح" }
        }"#;

        let layout: LanguageLayout =
            serde_json::from_str(sample_json).expect("Failed to parse LanguageLayout JSON");

        assert_eq!(layout.code, "ar");
        assert_eq!(layout.klid, "00000401");
        assert_eq!(layout.ligatures.get("b").map(String::as_str), Some("لا"));
        assert_eq!(layout.post_rules.len(), 2);
        assert_eq!(layout.post_rules[1], PostRule::GreekFinalSigma);
    }

    #[test]
    fn test_conversion_mode_helpers() {
        assert!(ConversionMode::LayoutSmart.is_smart());
        assert!(!ConversionMode::LayoutSelection.is_smart());
        assert!(ConversionMode::TranslitSmart.is_translit());
        assert!(!ConversionMode::LayoutSmart.is_translit());
    }
}