use crate::models::{KeyboardVariant, LanguageLayout};
use crate::variants::resolve_layout;
use std::collections::HashMap;

const RAW_LAYOUTS: &[(&str, &str)] = &[
    ("fa", include_str!("../../../layouts/fa.json")),
    ("ar", include_str!("../../../layouts/ar.json")),
    ("ru", include_str!("../../../layouts/ru.json")),
    ("he", include_str!("../../../layouts/he.json")),
    ("el", include_str!("../../../layouts/el.json")),
    ("hi", include_str!("../../../layouts/hi.json")),
    ("fr", include_str!("../../../layouts/fr.json")),
    ("de", include_str!("../../../layouts/de.json")),
    ("tr", include_str!("../../../layouts/tr.json")),
    ("uk", include_str!("../../../layouts/uk.json")),
    ("ckb", include_str!("../../../layouts/ckb.json")),
];

#[derive(Debug, Clone)]
pub struct LayoutRegistry {
    layouts: HashMap<String, LanguageLayout>,
}

impl LayoutRegistry {
    pub fn load_all() -> Result<Self, String> {
        let mut layouts = HashMap::with_capacity(RAW_LAYOUTS.len());

        for (code, raw_json) in RAW_LAYOUTS {
            let layout: LanguageLayout = serde_json::from_str(raw_json)
                .map_err(|e| format!("Failed to parse layout '{code}': {e}"))?;
            layouts.insert(layout.code.clone(), layout);
        }

        Ok(Self { layouts })
    }

    pub fn get(&self, code: &str) -> Option<&LanguageLayout> {
        self.layouts.get(code)
    }

    pub fn get_resolved(&self, code: &str, variant_id: Option<&str>) -> Option<LanguageLayout> {
        let base = self.layouts.get(code)?;
        Some(resolve_layout(base, variant_id))
    }

    pub fn get_by_klid(&self, klid: &str) -> Option<&LanguageLayout> {
        self.layouts.values().find(|l| {
            l.klid.eq_ignore_ascii_case(klid)
                || l.variants.iter().any(|v| v.klid.eq_ignore_ascii_case(klid))
        })
    }

    pub fn find_variant_by_klid(
        &self,
        klid: &str,
    ) -> Option<(&LanguageLayout, Option<&KeyboardVariant>)> {
        for layout in self.layouts.values() {
            if layout.klid.eq_ignore_ascii_case(klid) {
                return Some((layout, None));
            }
            if let Some(variant) = layout
                .variants
                .iter()
                .find(|v| v.klid.eq_ignore_ascii_case(klid))
            {
                return Some((layout, Some(variant)));
            }
        }
        None
    }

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
    fn test_load_all_11_languages() {
        let registry = LayoutRegistry::load_all().expect("All 11 layouts must load without error");
        let expected_codes = ["fa", "ar", "ru", "he", "el", "hi", "fr", "de", "tr", "uk", "ckb"];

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
    fn test_language_specific_features_and_variants() {
        let registry = LayoutRegistry::load_all().unwrap();

        let fa = registry.get("fa").unwrap();
        assert_eq!(fa.klid, "00000429");
        assert!(!fa.post_rules.is_empty());
        assert!(fa.variants.iter().any(|v| v.id == "fa_standard"));
        assert_eq!(registry.get_by_klid("00050429").unwrap().code, "fa");

        let ar = registry.get("ar").unwrap();
        assert_eq!(ar.ligatures.get("b").map(String::as_str), Some("\u{0644}\u{0627}"));
        assert_eq!(registry.get_by_klid("00010401").unwrap().code, "ar");

        let tr = registry.get("tr").unwrap();
        assert!(tr.variants.iter().any(|v| v.id == "tr_f"));
        assert_eq!(registry.get_by_klid("0001041F").unwrap().code, "tr");

        let he = registry.get("he").unwrap();
        assert!(he.ignore_caps_lock);

        let el = registry.get("el").unwrap();
        assert!(el.post_rules.contains(&PostRule::GreekFinalSigma));

        assert!(registry.get("fr").unwrap().is_latin);
        assert!(registry.get("de").unwrap().is_latin);
        assert_eq!(registry.get_by_klid("00000429").unwrap().code, "fa");
    }
}