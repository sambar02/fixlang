use crate::models::{ConversionDirection, LanguageLayout, PostRule};
use std::collections::HashMap;

/// تبدیل چیدمان کیبورد با پشتیبانی از تشخیص خودکار جهت، CapsLock، Ligatures و قوانین پس‌پردازش
pub fn convert_layout(
    text: &str,
    layout: &LanguageLayout,
    caps_lock_on: bool,
    current_klid: Option<&str>,
) -> (String, ConversionDirection) {
    let direction = detect_direction(text, layout, current_klid);

    let converted = match direction {
        ConversionDirection::ToTarget => convert_preserving_tokens(text, |tok| convert_to_target(tok, layout, caps_lock_on)),
        ConversionDirection::ToEnglish => convert_preserving_tokens(text, |tok| convert_to_english(tok, layout)),
    };

    (converted, direction)
}

/// تشخیص هوشمند جهت تبدیل:
/// - برای زبان‌های لاتین (fr/de): بر اساس زبان فعلی کیبورد ویندوز
/// - برای زبان‌های غیرلاتین: بر اساس شمارش کاراکترهای انگلیسی در برابر زبان هدف
fn detect_direction(
    text: &str,
    layout: &LanguageLayout,
    current_klid: Option<&str>,
) -> ConversionDirection {
    if layout.is_latin {
        if let Some(klid) = current_klid {
            if klid.eq_ignore_ascii_case(&layout.klid) {
                return ConversionDirection::ToEnglish;
            }
        }
        return ConversionDirection::ToTarget;
    }

    let mut en_count = 0usize;
    let mut target_count = 0usize;

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            en_count += 1;
        } else if is_target_char(ch, layout) {
            target_count += 1;
        }
    }

    if en_count >= target_count {
        ConversionDirection::ToTarget
    } else {
        ConversionDirection::ToEnglish
    }
}

fn is_target_char(ch: char, layout: &LanguageLayout) -> bool {
    if ch.is_ascii() {
        return false;
    }
    let ch_str = ch.to_string();
    layout.normal_map.values().any(|v| v == &ch_str)
        || layout.shift_map.values().any(|v| v == &ch_str)
        || layout.ligatures.values().any(|v| v.contains(ch))
}

fn convert_to_target(text: &str, layout: &LanguageLayout, caps_lock_on: bool) -> String {
    let mut result = String::with_capacity(text.len() * 2);

    for ch in text.chars() {
        let key_str = if caps_lock_on && ch.is_ascii_uppercase() {
            ch.to_ascii_lowercase().to_string()
        } else {
            ch.to_string()
        };

        // ۱. بررسی کلیدهای چندکاراکتری (مثل b -> لا در عربی)
        if let Some(lig) = layout.ligatures.get(&key_str) {
            result.push_str(lig);
            continue;
        }

        // ۲. مدیریت زبان‌هایی مثل عبری که حروف بزرگ ندارند
        if layout.ignore_caps_lock {
            let lower = ch.to_ascii_lowercase();
            if let Some(mapped) = layout.normal_map.get(&lower) {
                result.push_str(mapped);
            } else if let Some(mapped) = layout.shift_map.get(&ch) {
                result.push_str(mapped);
            } else {
                result.push(ch);
            }
            continue;
        }

        // ۳. نگاشت عادی و Shift با در نظر گرفتن وضعیت CapsLock
        if caps_lock_on && ch.is_ascii_uppercase() {
            let lower = ch.to_ascii_lowercase();
            if let Some(mapped) = layout.normal_map.get(&lower) {
                result.push_str(mapped);
            } else {
                result.push(ch);
            }
        } else if let Some(mapped) = layout.shift_map.get(&ch) {
            result.push_str(mapped);
        } else if let Some(mapped) = layout.normal_map.get(&ch) {
            result.push_str(mapped);
        } else if ch.is_ascii_uppercase() {
            let lower = ch.to_ascii_lowercase();
            if let Some(mapped) = layout.normal_map.get(&lower) {
                result.push_str(mapped);
            } else {
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }

    apply_post_rules(&result, &layout.post_rules)
}

fn convert_to_english(text: &str, layout: &LanguageLayout) -> String {
    // یکدست‌سازی پیش از تبدیل معکوس (مثلاً ي/ك عربی در متن فارسی)
    let mut normalized = text.to_string();
    for rule in &layout.post_rules {
        if let PostRule::Replace { from, to } = rule {
            normalized = normalized.replace(from, to);
        }
    }

    // ساخت جدول معکوس برای کلیدهای عادی و Shift
    let mut rev_single: HashMap<&str, char> = HashMap::new();
    for (k, v) in &layout.shift_map {
        rev_single.insert(v.as_str(), *k);
    }
    for (k, v) in &layout.normal_map {
        rev_single.insert(v.as_str(), *k);
    }

    // مرتب‌سازی ligatures از بلندترین به کوتاه‌ترین برای تطبیق دقیق
    let mut rev_ligatures: Vec<(&str, &str)> = layout
        .ligatures
        .iter()
        .map(|(k, v)| (v.as_str(), k.as_str()))
        .collect();
    rev_ligatures.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let mut result = String::with_capacity(normalized.len());
    let mut idx = 0;

    while idx < normalized.len() {
        let rest = &normalized[idx..];

        // ۱. بررسی ligatures چندکاراکتری (مثل لا -> b)
        let mut matched_lig = false;
        for (target_seq, en_key) in &rev_ligatures {
            if !target_seq.is_empty() && rest.starts_with(target_seq) {
                result.push_str(en_key);
                idx += target_seq.len();
                matched_lig = true;
                break;
            }
        }
        if matched_lig {
            continue;
        }

        // ۲. بررسی تک‌کاراکتر
        let ch = rest.chars().next().unwrap();
        let ch_len = ch.len_utf8();
        let ch_slice = &rest[..ch_len];

        if let Some(&en_ch) = rev_single.get(ch_slice) {
            result.push(en_ch);
        } else {
            result.push(ch);
        }

        idx += ch_len;
    }

    result
}

fn apply_post_rules(text: &str, rules: &[PostRule]) -> String {
    let mut result = text.to_string();

    for rule in rules {
        match rule {
            PostRule::Replace { from, to } => {
                result = result.replace(from, to);
            }
            PostRule::GreekFinalSigma => {
                result = apply_greek_final_sigma(&result);
            }
        }
    }

    result
}

/// قانون سیگمای پایانی یونانی: تبدیل σ در انتهای کلمه به ς
fn apply_greek_final_sigma(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());

    for (i, &ch) in chars.iter().enumerate() {
        if ch == 'σ' {
            let is_end_of_word = match chars.get(i + 1) {
                None => true,
                Some(&next) => !next.is_alphabetic(),
            };
            out.push(if is_end_of_word { 'ς' } else { 'σ' });
        } else {
            out.push(ch);
        }
    }

    out
}

/// تشخیص توکن‌هایی که نباید تغییر کنند (لینک، ایمیل، منشن، مسیر فایل و کد)
fn is_protected_token(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();

    // لینک‌ها
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || lower.starts_with("ftp://")
    {
        return true;
    }

    // منشن‌ها (مثل @username)
    if token.starts_with('@') && token.len() > 1 {
        return true;
    }

    // کدهای داخل بک‌تیک (مثل `cargo`)
    if token.starts_with('`') && token.ends_with('`') && token.len() >= 2 {
        return true;
    }

    // ایمیل‌ها (مثل test@gmail.com)
    if let Some(at_pos) = token.find('@') {
        let domain = &token[at_pos + 1..];
        if at_pos > 0 && domain.contains('.') && !domain.ends_with('.') {
            return true;
        }
    }

    // مسیرهای ویندوز (مثل C:\Users\...)
    if token.len() > 3 && token.as_bytes()[1] == b':' && token.as_bytes()[2] == b'\\' {
        return true;
    }

    false
}

/// اعمال تابع تبدیل روی متن با حفظ کامل فاصله‌ها، خط‌های جدید و توکن‌های محافظت‌شده
pub fn convert_preserving_tokens<F>(input: &str, mut convert_fn: F) -> String
where
    F: FnMut(&str) -> String,
{
    let mut result = String::with_capacity(input.len());
    let mut current_token = String::new();

    for ch in input.chars() {
        if ch.is_whitespace() {
            if !current_token.is_empty() {
                if is_protected_token(&current_token) {
                    result.push_str(&current_token);
                } else {
                    result.push_str(&convert_fn(&current_token));
                }
                current_token.clear();
            }
            result.push(ch);
        } else {
            current_token.push(ch);
        }
    }

    if !current_token.is_empty() {
        if is_protected_token(&current_token) {
            result.push_str(&current_token);
        } else {
            result.push_str(&convert_fn(&current_token));
        }
    }

    result
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::LayoutRegistry;

    #[test]
    fn test_persian_layout_and_caps() {
        let reg = LayoutRegistry::load_all().unwrap();
        let fa = reg.get("fa").unwrap();

        let (res, dir) = convert_layout("sghl", fa, false, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "سلام");

        // با CapsLock روشن
        let (res_caps, _) = convert_layout("SGHL", fa, true, None);
        assert_eq!(res_caps, "سلام");

        // حروف Shiftدار (آ)
        let (res_shift, _) = convert_layout("Hf", fa, false, None);
        assert_eq!(res_shift, "آب");

        // تبدیل معکوس به انگلیسی
        let (res_en, dir_en) = convert_layout("سلام", fa, false, None);
        assert_eq!(dir_en, ConversionDirection::ToEnglish);
        assert_eq!(res_en, "sghl");
    }

    #[test]
    fn test_arabic_ligatures() {
        let reg = LayoutRegistry::load_all().unwrap();
        let ar = reg.get("ar").unwrap();

        let (res, dir) = convert_layout("b", ar, false, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "لا");

        let (res_en, dir_en) = convert_layout("لا", ar, false, None);
        assert_eq!(dir_en, ConversionDirection::ToEnglish);
        assert_eq!(res_en, "b");
    }

    #[test]
    fn test_russian_layout() {
        let reg = LayoutRegistry::load_all().unwrap();
        let ru = reg.get("ru").unwrap();

        let (res, dir) = convert_layout("ghbdtn", ru, false, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "привет");

        let (res_edge, _) = convert_layout("`]", ru, false, None);
        assert_eq!(res_edge, "ёъ");
    }

    #[test]
    fn test_hebrew_ignore_caps_lock() {
        let reg = LayoutRegistry::load_all().unwrap();
        let he = reg.get("he").unwrap();

        let (res, dir) = convert_layout("AKUO", he, true, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "שלום");
    }

    #[test]
    fn test_greek_final_sigma() {
        let reg = LayoutRegistry::load_all().unwrap();
        let el = reg.get("el").unwrap();

        let (res, dir) = convert_layout("sosos", el, false, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "σοσος");
    }

    #[test]
    fn test_hindi_layout() {
        let reg = LayoutRegistry::load_all().unwrap();
        let hi = reg.get("hi").unwrap();

        let (res, dir) = convert_layout("kl", hi, false, None);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "कत");
    }

    #[test]
    fn test_french_azerty_by_klid() {
        let reg = LayoutRegistry::load_all().unwrap();
        let fr = reg.get("fr").unwrap();

        // زبان فعلی انگلیسی است -> تبدیل به فرانسوی
        let (to_fr, dir1) = convert_layout("qwerty", fr, false, Some("00000409"));
        assert_eq!(dir1, ConversionDirection::ToTarget);
        assert_eq!(to_fr, "azerty");

        // زبان فعلی فرانسوی است -> تبدیل به انگلیسی
        let (to_en, dir2) = convert_layout("azerty", fr, false, Some("0000040c"));
        assert_eq!(dir2, ConversionDirection::ToEnglish);
        assert_eq!(to_en, "qwerty");
    }

    #[test]
    fn test_german_qwertz_by_klid() {
        let reg = LayoutRegistry::load_all().unwrap();
        let de = reg.get("de").unwrap();

        let (to_de, dir1) = convert_layout("yz", de, false, Some("00000409"));
        assert_eq!(dir1, ConversionDirection::ToTarget);
        assert_eq!(to_de, "zy");

        let (to_en, dir2) = convert_layout("zy", de, false, Some("00000407"));
        assert_eq!(dir2, ConversionDirection::ToEnglish);
        assert_eq!(to_en, "yz");
    }

    #[test]
fn test_protected_tokens_preserved() {
    let input = "sghl https://github.com/sambar02 @ali test@gmail.com `rust`";
    let output = convert_preserving_tokens(input, |word| {
        if word == "sghl" {
            "سلام".to_string()
        } else {
            word.to_string()
        }
    });
    assert_eq!(
        output,
        "سلام https://github.com/sambar02 @ali test@gmail.com `rust`"
    );
}
}