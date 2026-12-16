use fixlang_core::converter::convert_layout;
use fixlang_core::detector::{dual_search, dual_search_auto, generate_search_aliases};
use fixlang_core::loader::LayoutRegistry;
use serde::Serialize;
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;

static REGISTRY: OnceLock<LayoutRegistry> = OnceLock::new();

fn registry() -> &'static LayoutRegistry {
    REGISTRY.get_or_init(|| LayoutRegistry::load_all().expect("Failed to load FixLang layouts"))
}

#[derive(Serialize)]
struct LangSummary {
    code: String,
    name: String,
    klid: String,
    is_latin: bool,
}

#[wasm_bindgen]
pub fn list_languages_json() -> String {
    let list: Vec<LangSummary> = registry()
        .all_sorted()
        .into_iter()
        .map(|l| LangSummary {
            code: l.code.clone(),
            name: l.name.clone(),
            klid: l.klid.clone(),
            is_latin: l.is_latin,
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
}

#[wasm_bindgen]
pub fn fix_layout_text(text: &str, lang_code: &str) -> String {
    match registry().get(lang_code) {
        Some(layout) => convert_layout(text, layout, false, None).0,
        None => text.to_string(),
    }
}

#[wasm_bindgen]
pub fn dual_search_json(query: &str, lang_code: &str) -> String {
    let res = if lang_code.is_empty() || lang_code.eq_ignore_ascii_case("auto") {
        dual_search_auto(query, registry(), None)
    } else if let Some(layout) = registry().get(lang_code) {
        dual_search(query, layout)
    } else {
        dual_search_auto(query, registry(), None)
    };
    serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string())
}

#[wasm_bindgen]
pub fn generate_aliases_json(terms_json: &str, lang_code: &str) -> String {
    let terms: Vec<String> = serde_json::from_str(terms_json).unwrap_or_default();
    let Some(layout) = registry().get(lang_code) else {
        return "[]".to_string();
    };
    let refs: Vec<&str> = terms.iter().map(String::as_str).collect();
    let aliases = generate_search_aliases(&refs, layout);
    serde_json::to_string(&aliases).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_list_languages_json() {
        let json = list_languages_json();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.len(), 11);
    }

    #[test]
    fn test_web_dual_search_json() {
        let json = dual_search_json("lv;c", "fa");
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["is_suspicious"], true);
        assert_eq!(parsed["dual_queries"][0], "lv;c");
        assert_eq!(parsed["dual_queries"][1], "\u{0645}\u{0631}\u{06A9}\u{0632}");
    }

    #[test]
    fn test_web_generate_aliases_json() {
        let input = "[\"\u{0645}\u{0631}\u{06A9}\u{0632}\", \"\u{0633}\u{0644}\u{0627}\u{0645}\"]";
        let json = generate_aliases_json(input, "fa");
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0]["mistyped"], "lv;c");
        assert_eq!(parsed[1]["mistyped"], "sghl");
    }
}