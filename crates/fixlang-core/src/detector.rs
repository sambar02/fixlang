use crate::converter::convert_layout;
use crate::loader::LayoutRegistry;
use crate::models::{ConversionDirection, LanguageLayout};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MistypeAnalysis {
    pub original: String,
    pub suggested: String,
    pub is_suspicious: bool,
    pub confidence: f32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DualSearchResult {
    pub original: String,
    pub fixed: String,
    pub language: String,
    pub is_suspicious: bool,
    pub confidence: f32,
    pub dual_queries: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchAlias {
    pub term: String,
    pub mistyped: String,
    pub language: String,
}

fn is_protected_or_ignorable(token: &str) -> bool {
    let t = token.trim();
    if t.chars().count() < 2 {
        return true;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || lower.starts_with("ftp://")
        || t.starts_with('@')
        || t.starts_with('#')
        || t.starts_with('/')
        || t.starts_with('\\')
    {
        return true;
    }
    if t.contains('@') && t.contains('.') {
        return true;
    }
    if t.contains("://") || t.contains("::") || t.contains("->") || t.contains("=>") {
        return true;
    }
    // Pure digits / version numbers
    if t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '_') {
        return true;
    }
    // Code identifiers (snake_case or camelCase with digits/underscores)
    if t.contains('_') {
        return true;
    }
    false
}

fn is_standard_english_contraction(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    if !lower.contains('\'') {
        return false;
    }
    let parts: Vec<&str> = lower.split('\'').collect();
    if parts.len() != 2 || parts[0].is_empty() {
        return false;
    }
    let left_ok = parts[0].chars().all(|c| c.is_ascii_alphabetic());
    let right_ok = matches!(parts[1], "s" | "t" | "m" | "re" | "ve" | "ll" | "d");
    left_ok && right_ok
}

fn is_english_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Score how unlikely a Latin-script token is to be valid English (0.0 = normal English, 1.0 = clearly mistyped).
fn latin_non_english_score(token: &str, layout: &LanguageLayout) -> (f32, &'static str) {
    let chars: Vec<char> = token.chars().collect();
    if chars.len() < 2 {
        return (0.0, "too_short");
    }

    if is_standard_english_contraction(token) {
        return (0.0, "english_contraction");
    }

    let mut score: f32 = 0.0;
    let mut reason = "normal";

    // 1. Strongest signal: layout punctuation (;, ', [, ], ,, \) embedded next to letters
    //    when that key maps to a real letter in the target language.
    let mut has_embedded_layout_punct = false;
    for (i, &ch) in chars.iter().enumerate() {
        if matches!(ch, ';' | '\'' | '[' | ']' | ',' | '\\' | '`' | '.' | '/') {
            let maps_to_alpha = layout
                .normal_map
                .get(&ch)
                .map(|s| s.chars().any(|c| c.is_alphabetic()))
                .unwrap_or(false);
            let adj_alpha = (i > 0 && chars[i - 1].is_ascii_alphabetic())
                || (i + 1 < chars.len() && chars[i + 1].is_ascii_alphabetic());
            // Trailing comma/period alone is normal English punctuation, ignore if only at the very end
            let is_trailing_normal_punct = (i == chars.len() - 1) && matches!(ch, ',' | '.' | ';');
            if maps_to_alpha && adj_alpha && !is_trailing_normal_punct {
                has_embedded_layout_punct = true;
                break;
            }
        }
    }

    if has_embedded_layout_punct {
        score += 0.90;
        reason = "embedded_layout_key";
    }

    let letters: Vec<char> = chars
        .iter()
        .copied()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    if letters.len() >= 3 {
        let vowel_count = letters.iter().filter(|&&c| is_english_vowel(c)).count();

        // 2. Zero English vowels in a 3+ letter word (e.g. sghl, ghbdtn, ghbdsn, pbt)
        if vowel_count == 0 {
            score += 0.85;
            if reason == "normal" {
                reason = "no_english_vowels";
            }
        } else {
            // Very high vowel ratio with rare vowel pairs (e.g. akuo)
            let vowel_ratio = vowel_count as f32 / letters.len() as f32;
            if letters.len() >= 4 && vowel_ratio >= 0.74 {
                score += 0.35;
            }
        }

        // 3. Long consonant run (>= 4 consonants in a row)
        let mut max_cons = 0usize;
        let mut cur_cons = 0usize;
        for &c in &letters {
            if is_english_vowel(c) {
                cur_cons = 0;
            } else {
                cur_cons += 1;
                if cur_cons > max_cons {
                    max_cons = cur_cons;
                }
            }
        }
        if max_cons >= 4 {
            score += 0.55;
            if reason == "normal" {
                reason = "long_consonant_cluster";
            }
        }

        // 4. Impossible / ultra-rare English bigrams
        const RARE_BIGRAMS: &[&str] = &[
            "qj", "qx", "qz", "qb", "qc", "qd", "qf", "qg", "qh", "qk", "ql", "qm", "qn", "qp",
            "qr", "qs", "qt", "qv", "qw", "qy", "jq", "jz", "jb", "jc", "jd", "jf", "jg", "jh",
            "jk", "jl", "jm", "jn", "jp", "jr", "js", "jt", "jv", "jw", "jx", "vq", "vx", "vz",
            "zx", "zj", "zk", "zq", "zv", "xj", "xq", "xz", "kj", "gj", "fj", "dj", "vj", "bj",
            "cj", "hj", "mj", "pj", "tj", "wj", "fv", "gv", "hv", "kv", "pv", "tv", "wv", "xv",
            "bf", "bg", "bk", "bv", "bx", "bz", "cf", "cg", "cv", "cx", "cz", "dk", "dx", "dz",
            "fg", "fh", "fk", "fw", "fx", "fz", "gb", "gc", "gf", "gk", "gx", "gz", "hb", "hc",
            "hd", "hf", "hg", "hh", "hk", "hm", "hx", "hz", "kb", "kc", "kf", "kg", "kx", "kz", "lh",
            "uo",
        ];
        let lower_word: String = letters.iter().collect();
        let mut bad_bigrams = 0usize;
        for pair in RARE_BIGRAMS {
            if lower_word.contains(pair) {
                bad_bigrams += 1;
            }
        }
        if bad_bigrams >= 2 {
            score += 0.75;
            if reason == "normal" {
                reason = "impossible_english_bigrams";
            }
        } else if bad_bigrams == 1 {
            score += 0.45;
            if reason == "normal" {
                reason = "rare_english_bigram";
            }
        }
    }

    (score.min(1.0), reason)
}

/// Analyze a single word against the given language layout.
pub fn analyze_word(
    word: &str,
    layout: &LanguageLayout,
    caps_lock_on: bool,
    current_klid: Option<&str>,
) -> MistypeAnalysis {
    let trimmed = word.trim();
    if is_protected_or_ignorable(trimmed) {
        return MistypeAnalysis {
            original: word.to_string(),
            suggested: word.to_string(),
            is_suspicious: false,
            confidence: 0.0,
            reason: "protected".to_string(),
        };
    }

    let (converted, direction) = convert_layout(trimmed, layout, caps_lock_on, current_klid);
    if converted == trimmed {
        return MistypeAnalysis {
            original: word.to_string(),
            suggested: word.to_string(),
            is_suspicious: false,
            confidence: 0.0,
            reason: "unchanged".to_string(),
        };
    }

    match direction {
        ConversionDirection::ToTarget => {
            if layout.is_latin {
                // For Latin-to-Latin (fr/de), only suggest when explicitly on mismatch or high score
                let (score, reason) = latin_non_english_score(trimmed, layout);
                let suspicious = score >= 0.65;
                return MistypeAnalysis {
                    original: word.to_string(),
                    suggested: converted,
                    is_suspicious: suspicious,
                    confidence: score,
                    reason: reason.to_string(),
                };
            }

            let (score, reason) = latin_non_english_score(trimmed, layout);
            // Verify converted target text looks like genuine target script letters
            let total_conv = converted.chars().count().max(1);
            let target_alpha = converted
                .chars()
                .filter(|c| c.is_alphabetic() && !c.is_ascii())
                .count();
            let target_ratio = target_alpha as f32 / total_conv as f32;

            let suspicious = score >= 0.60 && target_ratio >= 0.65;
            MistypeAnalysis {
                original: word.to_string(),
                suggested: converted,
                is_suspicious: suspicious,
                confidence: if suspicious { score } else { score * 0.5 },
                reason: reason.to_string(),
            }
        }
        ConversionDirection::ToEnglish => {
            // Non-Latin typed when user meant English (e.g. Persian/Russian -> "git", "hello")
            let conv_clean = converted.trim();
            let all_ascii_alpha = conv_clean.chars().count() >= 3
                && conv_clean.chars().all(|c| c.is_ascii_alphabetic());
            if !all_ascii_alpha {
                return MistypeAnalysis {
                    original: word.to_string(),
                    suggested: converted,
                    is_suspicious: false,
                    confidence: 0.0,
                    reason: "non_english_output".to_string(),
                };
            }

            let (bad_score, _) = latin_non_english_score(conv_clean, layout);
            // Conservative threshold so normal native words aren't falsely flagged
            let looks_like_clean_en = bad_score < 0.15;
            let conf = if looks_like_clean_en { 0.55 } else { 0.10 };
            MistypeAnalysis {
                original: word.to_string(),
                suggested: converted,
                is_suspicious: false,
                confidence: conf,
                reason: "reverse_to_english_candidate".to_string(),
            }
        }
    }
}

/// Dual Search Engine for websites & apps:
/// Analyzes a search query (single word or multi-word) and returns both original and fixed queries
/// when a keyboard-layout mistype is detected.
pub fn dual_search(query: &str, layout: &LanguageLayout) -> DualSearchResult {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return DualSearchResult {
            original: query.to_string(),
            fixed: query.to_string(),
            language: layout.code.clone(),
            is_suspicious: false,
            confidence: 0.0,
            dual_queries: vec![],
        };
    }

    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut suspicious_count = 0usize;
    let mut max_conf: f32 = 0.0;
    let mut fixed_tokens: Vec<String> = Vec::with_capacity(tokens.len());

    for tok in &tokens {
        let analysis = analyze_word(tok, layout, false, None);
        if analysis.is_suspicious {
            suspicious_count += 1;
            if analysis.confidence > max_conf {
                max_conf = analysis.confidence;
            }
            fixed_tokens.push(analysis.suggested);
        } else {
            fixed_tokens.push((*tok).to_string());
        }
    }

    let fixed_query = fixed_tokens.join(" ");
    let is_suspicious = suspicious_count > 0 && fixed_query != trimmed;

    let dual_queries = if is_suspicious {
        vec![trimmed.to_string(), fixed_query.clone()]
    } else {
        vec![trimmed.to_string()]
    };

    DualSearchResult {
        original: trimmed.to_string(),
        fixed: if is_suspicious {
            fixed_query
        } else {
            trimmed.to_string()
        },
        language: layout.code.clone(),
        is_suspicious,
        confidence: max_conf,
        dual_queries,
    }
}

/// Auto-detect best language from the registry for Dual Search when website doesn't specify one.
pub fn dual_search_auto(
    query: &str,
    registry: &LayoutRegistry,
    preferred_lang: Option<&str>,
) -> DualSearchResult {
    if let Some(code) = preferred_lang {
        if let Some(layout) = registry.get(code) {
            return dual_search(query, layout);
        }
    }

    let mut best: Option<DualSearchResult> = None;
    for layout in registry.all_sorted() {
        let res = dual_search(query, layout);
        if res.is_suspicious {
            match &best {
                None => best = Some(res),
                Some(prev) if res.confidence > prev.confidence => best = Some(res),
                _ => {}
            }
        }
    }

    best.unwrap_or_else(|| DualSearchResult {
        original: query.trim().to_string(),
        fixed: query.trim().to_string(),
        language: "en".to_string(),
        is_suspicious: false,
        confidence: 0.0,
        dual_queries: if query.trim().is_empty() {
            vec![]
        } else {
            vec![query.trim().to_string()]
        },
    })
}

/// White-Hat Search Synonym / Alias Generator for site search engines
/// (WooCommerce, Elasticsearch, MeiliSearch, Algolia).
/// Given native product/brand terms, generates their exact mistyped keyboard equivalents.
pub fn generate_search_aliases(terms: &[&str], layout: &LanguageLayout) -> Vec<SearchAlias> {
    let mut aliases = Vec::new();
    for &term in terms {
        let clean = term.trim();
        if clean.is_empty() {
            continue;
        }
        let (mistyped, _) = convert_layout(clean, layout, false, None);
        if !mistyped.is_empty() && mistyped != clean {
            aliases.push(SearchAlias {
                term: clean.to_string(),
                mistyped,
                language: layout.code.clone(),
            });
        }
    }
    aliases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detects_mistyped_words_across_languages() {
        let registry = LayoutRegistry::load_all().unwrap();

        // Persian: sghl -> Ø³Ù„Ø§Ù…, o,fd -> Ø®ÙˆØ¨ÛŒ, lv;c -> Ù…Ø±Ú©Ø²
        let fa = registry.get("fa").unwrap();
        let r1 = analyze_word("sghl", fa, false, None);
        assert!(r1.is_suspicious, "Expected 'sghl' to be flagged: {:?}", r1);
        assert_eq!(r1.suggested, "\u{0633}\u{0644}\u{0627}\u{0645}");

        let r2 = analyze_word("o,fd", fa, false, None);
        assert!(r2.is_suspicious, "Expected 'o,fd' to be flagged: {:?}", r2);
        assert_eq!(r2.suggested, "\u{062E}\u{0648}\u{0628}\u{06CC}");

        let r3 = analyze_word("lv;c", fa, false, None);
        assert!(r3.is_suspicious, "Expected 'lv;c' to be flagged: {:?}", r3);
        assert_eq!(r3.suggested, "\u{0645}\u{0631}\u{06A9}\u{0632}");

        // Russian: ghbdtn -> Ð¿Ñ€Ð¸Ð²ÐµÑ‚
        let ru = registry.get("ru").unwrap();
        let r_ru = analyze_word("ghbdtn", ru, false, None);
        assert!(r_ru.is_suspicious, "Expected 'ghbdtn' to be flagged: {:?}", r_ru);
        assert_eq!(r_ru.suggested, "\u{043F}\u{0440}\u{0438}\u{0432}\u{0435}\u{0442}");

        // Ukrainian: ghbdsn -> Ð¿Ñ€Ð¸Ð²Ñ–Ñ‚
        let uk = registry.get("uk").unwrap();
        let r_uk = analyze_word("ghbdsn", uk, false, None);
        assert!(r_uk.is_suspicious, "Expected 'ghbdsn' to be flagged: {:?}", r_uk);
        assert_eq!(r_uk.suggested, "\u{043F}\u{0440}\u{0438}\u{0432}\u{0456}\u{0442}");

        // Hebrew: akuo -> ×©×œ×•×
        let he = registry.get("he").unwrap();
        let r_he = analyze_word("akuo", he, false, None);
        assert!(r_he.is_suspicious, "Expected 'akuo' to be flagged: {:?}", r_he);
        assert_eq!(r_he.suggested, "\u{05E9}\u{05DC}\u{05D5}\u{05DD}");

        // Greek: kalhmera -> ÎºÎ±Î»Î·Î¼ÎµÏÎ±
        let el = registry.get("el").unwrap();
        let r_el = analyze_word("kalhmera", el, false, None);
        assert!(r_el.is_suspicious, "Expected 'kalhmera' to be flagged: {:?}", r_el);
    }

    #[test]
    fn test_does_not_flag_valid_english_or_protected_tokens() {
        let registry = LayoutRegistry::load_all().unwrap();
        let fa = registry.get("fa").unwrap();

        let safe_words = [
            "hello",
            "world",
            "github",
            "fixlang",
            "windows",
            "chrome",
            "telegram",
            "don't",
            "https://github.com",
            "user@example.com",
            "@sambar02",
            "snake_case",
            "2026",
        ];

        for w in safe_words {
            let res = analyze_word(w, fa, false, None);
            assert!(
                !res.is_suspicious,
                "False positive on safe word '{}': {:?}",
                w,
                res
            );
        }
    }

    #[test]
    fn test_dual_search_multiword_and_clean() {
        let registry = LayoutRegistry::load_all().unwrap();
        let fa = registry.get("fa").unwrap();

        let res = dual_search("sghl o,fd", fa);
        assert!(res.is_suspicious);
        assert_eq!(res.dual_queries.len(), 2);
        assert_eq!(res.dual_queries[0], "sghl o,fd");
        assert_eq!(
            res.dual_queries[1],
            "\u{0633}\u{0644}\u{0627}\u{0645} \u{062E}\u{0648}\u{0628}\u{06CC}"
        );

        let clean = dual_search("hello world", fa);
        assert!(!clean.is_suspicious);
        assert_eq!(clean.dual_queries, vec!["hello world"]);
    }

    #[test]
    fn test_generate_search_aliases() {
        let registry = LayoutRegistry::load_all().unwrap();
        let fa = registry.get("fa").unwrap();

        let aliases = generate_search_aliases(&["\u{0645}\u{0631}\u{06A9}\u{0632}"], fa);
        assert_eq!(aliases.len(), 1);
        assert_eq!(aliases[0].mistyped, "lv;c");
    }
}