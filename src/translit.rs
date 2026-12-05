use crate::models::{ConversionDirection, LanguageLayout, PostRule};
use std::collections::HashMap;
use std::time::Duration;

/// نتیجه تبدیل آوایی: (متن نهایی، جهت تبدیل، آیا از موتور آنلاین استفاده شد؟)
pub fn transliterate(
    text: &str,
    layout: &LanguageLayout,
    use_online: bool,
) -> (String, ConversionDirection, bool) {
    let direction = detect_translit_direction(text, layout);

    match direction {
        ConversionDirection::ToEnglish => {
            let converted = apply_greedy_map(text, &layout.translit_to_latin, false);
            (converted, direction, false)
        }
        ConversionDirection::ToTarget => {
            if use_online {
                if let Some(ref itc) = layout.google_itc {
                    if let Some(online_res) = google_transliterate(text, itc) {
                        let cleaned = apply_post_rules(&online_res, &layout.post_rules);
                        return (cleaned, direction, true);
                    }
                }
            }

            let offline_res = apply_greedy_map(text, &layout.translit_to_target, true);
            let cleaned = apply_post_rules(&offline_res, &layout.post_rules);
            (cleaned, direction, false)
        }
    }
}

/// تشخیص جهت تبدیل آوایی بر اساس تعداد حروف لاتین در برابر حروف غیرلاتین
fn detect_translit_direction(text: &str, layout: &LanguageLayout) -> ConversionDirection {
    if layout.is_latin {
        return ConversionDirection::ToTarget;
    }

    let mut latin_count = 0usize;
    let mut non_latin_count = 0usize;

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            latin_count += 1;
        } else if ch.is_alphabetic() {
            non_latin_count += 1;
        }
    }

    if latin_count >= non_latin_count {
        ConversionDirection::ToTarget
    } else {
        ConversionDirection::ToEnglish
    }
}

/// درخواست آنلاین به Google Input Tools با تایم‌اوت ۱.۵ ثانیه
fn google_transliterate(text: &str, itc: &str) -> Option<String> {
    if text.trim().is_empty() {
        return Some(text.to_string());
    }

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(1500))
        .build();

    let encoded = url_encode(text);
    let url = format!(
        "https://inputtools.google.com/request?text={encoded}&itc={itc}&num=1&cp=0&cs=1&ie=utf-8&oe=utf-8"
    );

    let response = agent.get(&url).call().ok()?;
    if response.status() != 200 {
        return None;
    }

    let body = response.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;

    if json.get(0)?.as_str()? != "SUCCESS" {
        return None;
    }

    let converted = json
        .get(1)?
        .get(0)?
        .get(1)?
        .get(0)?
        .as_str()?
        .to_string();

    Some(converted)
}

/// تبدیل آفلاین قاعده‌مند با اولویت بلندترین ترکیب (مثل shch قبل از sh و s)
fn apply_greedy_map(
    text: &str,
    map: &HashMap<String, String>,
    case_insensitive: bool,
) -> String {
    if map.is_empty() {
        return text.to_string();
    }

    let mut entries: Vec<(&str, &str)> = map
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let source = if case_insensitive {
        text.to_lowercase()
    } else {
        text.to_string()
    };

    let mut out = String::with_capacity(source.len() * 2);
    let mut idx = 0;

    while idx < source.len() {
        let rest = &source[idx..];
        let mut matched = false;

        for &(pattern, replacement) in &entries {
            if !pattern.is_empty() && rest.starts_with(pattern) {
                out.push_str(replacement);
                idx += pattern.len();
                matched = true;
                break;
            }
        }

        if !matched {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            idx += ch.len_utf8();
        }
    }

    out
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

fn apply_greek_final_sigma(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());

    for (i, &ch) in chars.iter().enumerate() {
        if ch == 'σ' {
            let is_end = match chars.get(i + 1) {
                None => true,
                Some(&next) => !next.is_alphabetic(),
            };
            out.push(if is_end { 'ς' } else { 'σ' });
        } else {
            out.push(ch);
        }
    }

    out
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::LayoutRegistry;

    #[test]
    fn test_offline_persian_translit() {
        let reg = LayoutRegistry::load_all().unwrap();
        let fa = reg.get("fa").unwrap();

        let (res, dir, used_online) = transliterate("salam", fa, false);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert!(!used_online);
        assert_eq!(res, "سالام");

        let (rev, rev_dir, _) = transliterate("سلام", fa, false);
        assert_eq!(rev_dir, ConversionDirection::ToEnglish);
        assert_eq!(rev, "slam");
    }

    #[test]
    fn test_offline_arabic_arabizi() {
        let reg = LayoutRegistry::load_all().unwrap();
        let ar = reg.get("ar").unwrap();

        let (res, dir, used_online) = transliterate("372", ar, false);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert!(!used_online);
        assert_eq!(res, "عحء");
    }

    #[test]
    fn test_offline_russian_multi_char() {
        let reg = LayoutRegistry::load_all().unwrap();
        let ru = reg.get("ru").unwrap();

        let (res, dir, _) = transliterate("shch zh", ru, false);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert_eq!(res, "щ ж");
    }

    #[test]
    fn test_offline_greek_final_sigma() {
        let reg = LayoutRegistry::load_all().unwrap();
        let el = reg.get("el").unwrap();

        let (res, _, _) = transliterate("sosos", el, false);
        assert_eq!(res, "σοσος");
    }

    #[test]
    fn test_hybrid_online_or_fallback() {
        let reg = LayoutRegistry::load_all().unwrap();
        let fa = reg.get("fa").unwrap();

        // اگر اینترنت وصل باشد آنلاین برمی‌گرداند، اگر قطع باشد بدون خطا به آفلاین سوییچ می‌کند
        let (res, dir, _used_online) = transliterate("salam", fa, true);
        assert_eq!(dir, ConversionDirection::ToTarget);
        assert!(!res.is_empty());
    }
}