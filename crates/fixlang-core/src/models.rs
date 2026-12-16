use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PostRule {
    Replace { from: String, to: String },
    GreekFinalSigma,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeyboardVariant {
    pub id: String,
    pub name: String,
    pub klid: String,
    #[serde(default)]
    pub normal_map: HashMap<char, String>,
    #[serde(default)]
    pub shift_map: HashMap<char, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageLayout {
    pub code: String,
    pub name: String,
    pub klid: String,
    #[serde(default)]
    pub google_itc: Option<String>,
    #[serde(default)]
    pub is_latin: bool,
    #[serde(default)]
    pub ignore_caps_lock: bool,
    pub normal_map: HashMap<char, String>,
    #[serde(default)]
    pub shift_map: HashMap<char, String>,
    #[serde(default)]
    pub ligatures: HashMap<String, String>,
    #[serde(default)]
    pub post_rules: Vec<PostRule>,
    #[serde(default)]
    pub translit_to_target: HashMap<String, String>,
    #[serde(default)]
    pub translit_to_latin: HashMap<String, String>,
    #[serde(default)]
    pub variants: Vec<KeyboardVariant>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversionMode {
    LayoutSmart,
    LayoutSelection,
    LayoutLastWord,
    TranslitSmart,
    TranslitSelection,
}

impl ConversionMode {
    pub fn is_smart(self) -> bool {
        matches!(self, Self::LayoutSmart | Self::LayoutLastWord | Self::TranslitSmart)
    }

    pub fn is_last_word(self) -> bool {
        matches!(self, Self::LayoutLastWord)
    }

    pub fn is_translit(self) -> bool {
        matches!(self, Self::TranslitSmart | Self::TranslitSelection)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionDirection {
    ToTarget,
    ToEnglish,
}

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

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "system".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub active_language: String,
    #[serde(default)]
    pub active_variants: HashMap<String, String>,
    pub auto_switch_language: bool,
    pub online_translit: bool,
    pub show_notifications: bool,
    pub run_at_startup: bool,
    #[serde(default = "default_true")]
    pub smart_popup: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    pub hotkeys: HotkeyConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_language: "fa".to_string(),
            active_variants: HashMap::new(),
            auto_switch_language: true,
            online_translit: true,
            show_notifications: true,
            run_at_startup: false,
            smart_popup: true,
            theme: default_theme(),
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
            "name": "Arabic",
            "klid": "00000401",
            "google_itc": "ar-t-i0-und",
            "is_latin": false,
            "normal_map": { "a": "\u0634", "s": "\u0633" },
            "shift_map": { "A": "\u0650" },
            "ligatures": { "b": "\u0644\u0627" },
            "post_rules": [
                { "type": "replace", "from": "\u064A", "to": "\u06CC" },
                { "type": "greek_final_sigma" }
            ],
            "translit_to_target": { "3": "\u0639", "7": "\u062D" }
        }"#;

        let layout: LanguageLayout =
            serde_json::from_str(sample_json).expect("Failed to parse LanguageLayout JSON");

        assert_eq!(layout.code, "ar");
        assert_eq!(layout.klid, "00000401");
        assert_eq!(layout.ligatures.get("b").map(String::as_str), Some("\u{0644}\u{0627}"));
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