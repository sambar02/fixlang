/**
 * FixLang Web & App SDK v0.3.0
 * Dual Search + Layout Fixer + White-Hat Search Alias Generator
 * Zero-dependency JS runtime powered by FixLang's 11-language layout database.
 */
(function (global) {
  "use strict";

  const LAYOUTS_LIST = ;
  const LAYOUTS = {};
  for (const item of LAYOUTS_LIST) {
    LAYOUTS[item.code] = item;
  }

  const RARE_BIGRAMS = [
    "qj","qx","qz","qb","qc","qd","qf","qg","qh","qk","ql","qm","qn","qp","qr","qs","qt","qv","qw","qy",
    "jq","jz","jb","jc","jd","jf","jg","jh","jk","jl","jm","jn","jp","jr","js","jt","jv","jw","jx",
    "vq","vx","vz","zx","zj","zk","zq","zv","xj","xq","xz","kj","gj","fj","dj","vj","bj","cj","hj",
    "mj","pj","tj","wj","fv","gv","hv","kv","pv","tv","wv","xv","bf","bg","bk","bv","bx","bz","cf",
    "cg","cv","cx","cz","dk","dx","dz","fg","fh","fk","fw","fx","fz","gb","gc","gf","gk","gx","gz",
    "hb","hc","hd","hf","hg","hh","hk","hm","hx","hz","kb","kc","kf","kg","kx","kz","lh","uo"
  ];

  function isVowel(c) {
    return "aeiouy".includes(c.toLowerCase());
  }

  function isProtected(tok) {
    const t = tok.trim();
    if (t.length < 2) return true;
    const low = t.toLowerCase();
    if (low.startsWith("http://") || low.startsWith("https://") || low.startsWith("www.") ||
        t.startsWith("@") || t.startsWith("#") || t.startsWith("/") || t.includes("_")) {
      return true;
    }
    if (t.includes("@") && t.includes(".")) return true;
    if (/^[0-9.\-_]+$/.test(t)) return true;
    return false;
  }

  function buildReverseMap(layout) {
    const rev = {};
    for (const [k, v] of Object.entries(layout.normal_map || {})) {
      if (v && !rev[v]) rev[v] = k;
    }
    for (const [k, v] of Object.entries(layout.shift_map || {})) {
      if (v && !rev[v]) rev[v] = k;
    }
    return rev;
  }

  function convertToken(tok, layout) {
    if (isProtected(tok)) return { out: tok, dir: "none" };
    let enCount = 0;
    let targetCount = 0;
    const rev = buildReverseMap(layout);

    for (const ch of tok) {
      if (/[a-zA-Z]/.test(ch)) enCount++;
      else if (rev[ch]) targetCount++;
    }

    const toTarget = layout.is_latin ? true : enCount >= targetCount;
    let out = "";
    if (toTarget) {
      for (const ch of tok) {
        if (layout.shift_map && layout.shift_map[ch] !== undefined) out += layout.shift_map[ch];
        else if (layout.normal_map && layout.normal_map[ch] !== undefined) out += layout.normal_map[ch];
        else if (layout.normal_map && layout.normal_map[ch.toLowerCase()] !== undefined) out += layout.normal_map[ch.toLowerCase()];
        else out += ch;
      }
      return { out, dir: "to_target" };
    } else {
      for (const ch of tok) {
        out += rev[ch] !== undefined ? rev[ch] : ch;
      }
      return { out, dir: "to_english" };
    }
  }

  function scoreSuspicious(tok, layout) {
    if (isProtected(tok)) return 0;
    let score = 0;
    const punct = ";'[],\\`./";
    for (let i = 0; i < tok.length; i++) {
      const ch = tok[i];
      if (punct.includes(ch)) {
        const mapped = (layout.normal_map || {})[ch] || "";
        const mapsAlpha = /\p{L}/u.test(mapped);
        const adjAlpha = (i > 0 && /[a-zA-Z]/.test(tok[i - 1])) || (i + 1 < tok.length && /[a-zA-Z]/.test(tok[i + 1]));
        const trailing = (i === tok.length - 1) && ",.;".includes(ch);
        if (mapsAlpha && adjAlpha && !trailing) {
          score += 0.9;
          break;
        }
      }
    }

    const letters = tok.replace(/[^a-zA-Z]/g, "").toLowerCase();
    if (letters.length >= 3) {
      let vowels = 0, maxCons = 0, curCons = 0;
      for (const c of letters) {
        if (isVowel(c)) { vowels++; curCons = 0; }
        else { curCons++; if (curCons > maxCons) maxCons = curCons; }
      }
      if (vowels === 0) score += 0.85;
      else if (letters.length >= 4 && vowels / letters.length >= 0.74) score += 0.35;
      if (maxCons >= 4) score += 0.55;

      let bad = 0;
      for (const bg of RARE_BIGRAMS) {
        if (letters.includes(bg)) bad++;
      }
      if (bad >= 2) score += 0.75;
      else if (bad === 1) score += 0.45;
    }
    return Math.min(1, score);
  }

  function fixLayout(text, langCode) {
    const layout = LAYOUTS[langCode];
    if (!layout) return text;
    return text.split(/(\s+)/).map(part => /\s+/.test(part) ? part : convertToken(part, layout).out).join("");
  }

  function dualSearch(query, langCode) {
    const trimmed = (query || "").trim();
    const layout = LAYOUTS[langCode];
    if (!trimmed || !layout) {
      return { original: trimmed, fixed: trimmed, language: langCode || "en", is_suspicious: false, confidence: 0, dual_queries: trimmed ? [trimmed] : [] };
    }

    const tokens = trimmed.split(/\s+/);
    let maxConf = 0;
    let suspCount = 0;
    const fixedTokens = tokens.map(tok => {
      const conv = convertToken(tok, layout);
      if (conv.dir === "to_target" && conv.out !== tok) {
        const sc = scoreSuspicious(tok, layout);
        if (sc >= 0.60) {
          suspCount++;
          if (sc > maxConf) maxConf = sc;
          return conv.out;
        }
      }
      return tok;
    });

    const fixed = fixedTokens.join(" ");
    const is_suspicious = suspCount > 0 && fixed !== trimmed;
    return {
      original: trimmed,
      fixed: is_suspicious ? fixed : trimmed,
      language: layout.code,
      is_suspicious,
      confidence: Number(maxConf.toFixed(2)),
      dual_queries: is_suspicious ? [trimmed, fixed] : [trimmed]
    };
  }

  function generateAliases(terms, langCode) {
    const layout = LAYOUTS[langCode];
    if (!layout) return [];
    const out = [];
    for (const raw of terms) {
      const term = (raw || "").trim();
      if (!term) continue;
      const mistyped = fixLayout(term, langCode);
      if (mistyped && mistyped !== term) {
        out.push({ term, mistyped, language: langCode });
      }
    }
    return out;
  }

  global.FixLang = {
    version: "0.3.0",
    listLanguages: () => LAYOUTS_LIST.map(({ code, name, is_latin }) => ({ code, name, is_latin })),
    fixLayout,
    dualSearch,
    generateAliases
  };
})(typeof window !== "undefined" ? window : globalThis);