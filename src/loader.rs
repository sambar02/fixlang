use crate::models::LanguageLayout;
use std::collections::HashMap;

const RAW_LAYOUTS: &[(&str, &str)] = &[
    ("fa", include_str!("../layouts/fa.json")),
    ("ar", include_str!("../layouts/ar.json")),
    ("ru", include_str!("../layouts/ru.json")),
    ("he", include_str!("../layouts/he.json")),
    ("el", include_str!("../layouts/el.json")),
    ("hi", include_str!("../layouts/hi.json")),
    ("fr", include_str!("../layouts/fr.json")),
    ("de", include_str!("../layouts/de.json")),
    ("tr", include_str!("../layouts/tr.json")),
    ("uk", include_str!("../layouts/uk.json")),
    ("ckb", include_str!("../layouts/ckb.json")),
    
];

/// مخزن نگهداری تمام چیدمان‌های زبان بارگذاری‌شده در حافظه
#[derive(Debug, Clone)]
pub struct LayoutRegistry {
    layouts: HashMap<String, LanguageLayout>,
}

impl LayoutRegistry {
    /// بارگذاری هر ۸ زبان قفل‌شده درون باینری
    pub fn load_all() -> Result<Self, String> {
        let mut layouts = HashMap::with_capacity(RAW_LAYOUTS.len());

        for (code, raw_json) in RAW_LAYOUTS {
            let layout: LanguageLayout = serde_json::from_str(raw_json)
                .map_err(|e| format!("Failed to parse layout '{code}': {e}"))?;
            layouts.insert(layout.code.clone(), layout);
        }

        Ok(Self { layouts })
    }

    /// دریافت اطلاعات زبان با کد دوحرفی (مثلاً "fa")
    pub fn get(&self, code: &str) -> Option<&LanguageLayout> {
        self.layouts.get(code)
    }

    /// دریافت اطلاعات زبان با شناسه KLID ویندوز (مثلاً "00000429")
    pub fn get_by_klid(&self, klid: &str) -> Option<&LanguageLayout> {
        self.layouts
            .values()
            .find(|l| l.klid.eq_ignore_ascii_case(klid))
    }

    /// لیست مرتب‌شده تمام زبان‌های پشتیبانی‌شده (برای منوی Tray)
    pub fn all_sorted(&self) -> Vec<&LanguageLayout> {
        let mut list: Vec<&LanguageLayout> = self.layouts.values().collect();
        list.sort_by(|a, b| a.code.cmp(&b.code));
        list
    }

    
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PostRule;

    #[test]
    fn test_load_all_8_languages() {
        let registry = LayoutRegistry::load_all().expect("All 8 layouts must load without error");
        let expected_codes = ["fa", "ar", "ru", "he", "el", "hi", "fr", "de"];

        assert_eq!(registry.all_sorted().len(), 11);

        for code in expected_codes {
            let layout = registry
                .get(code)
                .unwrap_or_else(|| panic!("Missing layout for '{code}'"));
            assert_eq!(layout.code, code);
            assert!(!layout.klid.is_empty());
            assert!(!layout.normal_map.is_empty());
        }
    }

    #[test]
    fn test_language_specific_features() {
        let registry = LayoutRegistry::load_all().unwrap();

        // فارسی: یکدست‌سازی ي/ك
        let fa = registry.get("fa").unwrap();
        assert_eq!(fa.klid, "00000429");
        assert!(!fa.post_rules.is_empty());

        // عربی: ligature کلید b -> لا
        let ar = registry.get("ar").unwrap();
        assert_eq!(ar.ligatures.get("b").map(String::as_str), Some("لا"));

        // عبری: نادیده گرفتن CapsLock
        let he = registry.get("he").unwrap();
        assert!(he.ignore_caps_lock);

        // یونانی: قانون سیگمای پایانی
        let el = registry.get("el").unwrap();
        assert!(el.post_rules.contains(&PostRule::GreekFinalSigma));

        // فرانسوی و آلمانی: پرچم is_latin
        assert!(registry.get("fr").unwrap().is_latin);
        assert!(registry.get("de").unwrap().is_latin);

        // جستجو با KLID
        assert_eq!(registry.get_by_klid("00000429").unwrap().code, "fa");
    }
}