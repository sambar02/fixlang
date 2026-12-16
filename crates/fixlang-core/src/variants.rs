use crate::models::LanguageLayout;
use std::collections::HashMap;

/// Merge a selected keyboard variant on top of its base language layout.
pub fn resolve_layout(base: &LanguageLayout, variant_id: Option<&str>) -> LanguageLayout {
    let Some(id) = variant_id else {
        return base.clone();
    };
    let Some(variant) = base.variants.iter().find(|v| v.id == id) else {
        return base.clone();
    };

    let mut resolved = base.clone();
    resolved.klid = variant.klid.clone();
    for (&k, v) in &variant.normal_map {
        resolved.normal_map.insert(k, v.clone());
    }
    for (&k, v) in &variant.shift_map {
        resolved.shift_map.insert(k, v.clone());
    }
    resolved
}

/// Convert text typed under `from_layout` (wrong variant) into `to_layout` (intended variant)
/// by mapping each character back to its physical US-QWERTY key and forward into `to_layout`.
pub fn convert_between_variants(
    text: &str,
    from_layout: &LanguageLayout,
    to_layout: &LanguageLayout,
) -> String {
    let mut from_normal_rev: HashMap<char, char> = HashMap::new();
    for (&phys, out) in &from_layout.normal_map {
        let mut chars = out.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            from_normal_rev.entry(ch).or_insert(phys);
        }
    }

    let mut from_shift_rev: HashMap<char, char> = HashMap::new();
    for (&phys, out) in &from_layout.shift_map {
        let mut chars = out.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            from_shift_rev.entry(ch).or_insert(phys);
        }
    }

    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(&phys) = from_normal_rev.get(&ch) {
            if let Some(mapped) = to_layout.normal_map.get(&phys) {
                result.push_str(mapped);
            } else {
                result.push(phys);
            }
        } else if let Some(&phys) = from_shift_rev.get(&ch) {
            if let Some(mapped) = to_layout.shift_map.get(&phys) {
                result.push_str(mapped);
            } else {
                result.push(phys);
            }
        } else if ch.is_ascii() {
            if let Some(mapped) = to_layout.normal_map.get(&ch) {
                result.push_str(mapped);
            } else if let Some(mapped) = to_layout.shift_map.get(&ch) {
                result.push_str(mapped);
            } else {
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }

    result
}

/// Convert between English UK (00000809) and English US (00000409) mismatched symbols.
pub fn convert_en_us_uk(text: &str, from_uk_to_us: bool) -> String {
    text.chars()
        .map(|ch| {
            if from_uk_to_us {
                match ch {
                    '"' => '@',
                    '@' => '"',
                    '\u{00A3}' => '#',
                    '~' => '|',
                    '#' => '\\',
                    _ => ch,
                }
            } else {
                match ch {
                    '@' => '"',
                    '"' => '@',
                    '#' => '\u{00A3}',
                    '|' => '~',
                    '\\' => '#',
                    _ => ch,
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::LayoutRegistry;

    #[test]
    fn test_persian_standard_and_legacy_variants() {
        let registry = LayoutRegistry::load_all().unwrap();
        let fa_legacy = registry.get("fa").unwrap();
        let fa_standard = resolve_layout(fa_legacy, Some("fa_standard"));

        assert_eq!(fa_standard.klid, "00050429");

        // User typed with Standard muscle memory (m=pe) while Windows was on Legacy (m=yeh-hamza)
        let mistyped_on_legacy = "\u{0626}\u{0633}\u{0631}";
        let fixed_to_standard = convert_between_variants(mistyped_on_legacy, fa_legacy, &fa_standard);
        assert_eq!(fixed_to_standard, "\u{067E}\u{0633}\u{0631}");

        // User typed with Legacy muscle memory (\=pe) while Windows was on Standard (\=\)
        let mistyped_on_standard = "\\\u{0633}\u{0631}";
        let fixed_to_legacy = convert_between_variants(mistyped_on_standard, &fa_standard, fa_legacy);
        assert_eq!(fixed_to_legacy, "\u{067E}\u{0633}\u{0631}");
    }

    #[test]
    fn test_turkish_f_to_q_variant() {
        let registry = LayoutRegistry::load_all().unwrap();
        let tr_q = registry.get("tr").unwrap();
        let tr_f = resolve_layout(tr_q, Some("tr_f"));

        assert_eq!(tr_f.klid, "0001041F");

        // Physical Q keys for "merhaba" produce "s\u{011F}\u{0131}tu\u{00E7}u" when Windows is on Turkish F
        let mistyped = "s\u{011F}\u{0131}tu\u{00E7}u";
        let fixed = convert_between_variants(mistyped, &tr_f, tr_q);
        assert_eq!(fixed, "merhaba");
    }

    #[test]
    fn test_arabic_102_to_101_variant() {
        let registry = LayoutRegistry::load_all().unwrap();
        let ar_101 = registry.get("ar").unwrap();
        let ar_102 = resolve_layout(ar_101, Some("ar_102"));

        assert_eq!(ar_102.klid, "00010401");
        assert_eq!(ar_102.normal_map.get(&'\\').map(String::as_str), Some("\u{0630}"));
    }

    #[test]
    fn test_english_uk_us_swap() {
        assert_eq!(convert_en_us_uk("\"user@mail.com\"", true), "@user\"mail.com@");
        assert_eq!(convert_en_us_uk("\u{00A3}tag", true), "#tag");
        assert_eq!(convert_en_us_uk("#tag", false), "\u{00A3}tag");
    }
}