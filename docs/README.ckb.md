<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 زمانەکان:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · **🇮🇶 کوردی**

# ⚡ FixLang

### چیتر دەقی هەڵە مەسڕەوە! بە یەک دوگمە کیبۆردەکەت چاک بکە.

**ئامرازێکی زیرەک، خێرا و پۆرتەبڵ بۆ ویندۆز (بە Rust) بۆ چاککردنەوەی خێرای کیبۆرد و گۆڕینی لاتینی لە ١١ زماندا بێ دامەزراندن.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**داگرتنی FixLang-Windows-x64.exe (بێ پێویستی بە دامەزراندن)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*کارکردنی بێدەنگ لە تەنیشت کاتژمێر • ~0% CPU • سەرچاوە کراوە*

</div>

---

<div dir="rtl">

## 😤 کێشەی هەموو بەکارهێنەرێکی دووزمانە

نامەیەکی تەواو دەنوسیت و دەبینیت بە هەڵە `sghl` نوسراوە چونکە کیبۆردەکەت لەسەر زمانی هەڵە بووە.

سڕینەوە و نوسینەوە کاتت دەگرێت و بەرنامە قورسەکان ١٥٠ مێگابایت ڕام دەخۆن.

**FixLang لە ٠.١ چرکەدا چارەسەری دەکات:**
1. **`Alt + Q`** دابگرە — دەقەکە چاک دەبێت **و** زمانی ویندۆزیش خۆکارانە دەگۆڕێت.
2. **`Alt + W`** دابگرە — بە لاتینی بنوسە (`slaw`) و بیگۆڕە بۆ کوردی (**گوگڵ + ئۆفلاین**).

---

## ✨ بۆچی FixLang؟

| تایبەتمەندی | ⚡ FixLang (Rust) | ئامرازە ئاساییەکان |
| :--- | :---: | :--- |
| **قەبارەی فایل** | **~1.6 MB** (تەنها یەک `.exe`) | 40 MB – 150 MB+ |
| **دامەزراندن** | **نەخێر** (100% پۆرتەبڵ) | دامەزرێنەری قورس |
| **ناسینەوەی خۆکار** | **بەڵێ** (Windows KLIDs) | ڕێکخستنی دەستی |
| **گۆڕینی لاتینی** | **ئۆنلاین + ئۆفلاین** | زۆربەی کات نییە |
| **گۆڕینی خۆکاری زمان** | **بەڵێ** (Win32 API) | ناجێگیر |
| **بەکارهێنانی CPU** | **~0.0%** (Native Event Loop) | بەکارهێنانی زۆری RAM |

---

## 🚀 دەستپێکردنی خێرا لە ٣٠ چرکەدا

1. فایلی [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) **دابگرە**.
2. **دووجار کرتەی لێ بکە** — ئایکۆنی شینی **`F`** لە تەنیشت کاتژمێر دەردەکەوێت.
3. لە هەر بەرنامەیەک **بنوسە** و کورتکراوەکان بەکاربهێنە.

---

## ⌨️ کورتکراوە سەرەکییەکان

| کورتکراوە | دۆخ | کارکردن | گۆڕینی خۆکاری زمان؟ |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **چاککردنی کیبۆرد (زیرەک)** | دەقی دیاریکراو یان هەموو خانەکە چاک دەکات | ✅ **بەڵێ** |
| `Ctrl + Alt + Q` | **چاککردنی کیبۆرد (دیاریکراو)** | *تەنها* دەقی دیاریکراو چاک دەکات | ❌ **نەخێر** |
| `Alt + W` | **لاتینی بۆ کوردی (زیرەک)** | slaw ➔ سڵاو (ئۆنلاین + ئۆفلاین) | ✅ **بەڵێ** |
| `Ctrl + Alt + W` | **لاتینی بۆ کوردی (دیاریکراو)** | *تەنها* دەقی دیاریکراو دەگۆڕێت | ❌ **نەخێر** |

> 💡 **تێبینی:** کرتەی ڕاست لە ئایکۆنەکە بکە ← **Open `config.json`** ← گۆڕینی کورتکراوە ← **Reload config**.

---

## 🌍 ڕێنمایی ١١ زمانی ناوخۆیی

FixLang پشتگیری **١١ زمان** دەکات. هەرکات ویستت لە **Tray Icon ← Active Language** بیگۆڕە.

| Language | Code | Layout Fix (`Alt + Q`) | Transliteration (`Alt + W`) | Smart Features |
| :--- | :---: | :--- | :--- | :--- |
| **🇮🇷 Persian (Farsi)** | `fa` | `sghl` ➔ `سلام` | `salam chetori` ➔ `سلام چطوری` | Full Shift/CapsLock + ZWNJ handling |
| **🇸🇦 Arabic** | `ar` | `sghl` ➔ `سلام` | `marhaba` ➔ `مرحبا` | Ligatures (`لا`) + Arabizi support |
| **🇷🇺 Russian** | `ru` | `ghbdtn` ➔ `привет` | `privet` ➔ `привет` | Multi-char phonetic rules (`shch`, `zh`) |
| **🇮🇱 Hebrew** | `he` | `akuo` ➔ `שלום` | `shalom` ➔ `שלום` | Smart CapsLock-safe mapping |
| **🇬🇷 Greek** | `el` | `kalhmera` ➔ `καλημερα` | `kalimera` ➔ `καλημέρα` | Automatic final sigma (`ς`) rules |
| **🇮🇳 Hindi** | `hi` | InScript QWERTY ➔ देवनागरी | `namaste` ➔ `नमस्ते` | Devanagari phonetic + layout mapping |
| **🇫🇷 French (AZERTY)** | `fr` | `qzerty` ↔ `azerty` | Hybrid Latin/Accent support | Native KLID-aware AZERTY ↔ QWERTY |
| **🇩🇪 German (QWERTZ)** | `de` | `zour` ↔ `your` | Hybrid Latin/Umlaut support | Native KLID-aware QWERTZ ↔ QWERTY |
| **🇹🇷 Turkish (Q)** | `tr` | `i[,.;` ➔ `ığöçş` | `sh` ➔ `ş`, `ch` ➔ `ç` | Turkish Q ↔ QWERTY + `İ`/`ı` handling |
| **🇺🇦 Ukrainian** | `uk` | `ghbdsn` ➔ `привіт` | `pryvit` ➔ `привіт` | Full Cyrillic + `ї`, `є`, `ґ` support |
| **🇮🇶 Kurdish Sorani** | `ckb` | `sghl` ➔ `سڵاو` | `slaw` ➔ `سڵاو` | RTL Sorani layout + phonetic mapping |

<details>
<summary><b>📖 کرتە بکە بۆ بینینی نموونەکان</b></summary>

1. **هەموو ڕستەکە (`Alt + Q`):** بە یەک دوگمە ڕستە هەڵەکە چاک بکە.
2. **تەنها یەک وشە (`Ctrl + Alt + Q`):** وشەکە دیاری بکە و `Ctrl + Alt + Q` دابگرە.
3. **لاتینی (`Alt + W`):** `slaw` بنوسە و `Alt + W` دابگرە ➔ `سڵاو`.

</details>

---

## ⚙️ ڕێکخستنەکان

کرتەی ڕاست لە **FixLang (`F`)** بکە:

* **Active Language:** گۆڕینی خێرا لە نێوان ١١ زماندا.
* **Auto-Switch Windows Language:** چالاک/ناچالاک کردنی گۆڕینی خۆکاری زمان.
* **Online Transliteration (Google):** دۆخی ئۆنلاین+ئۆفلاین یان ١٠٠٪ ئۆفلاین.
* **Run at Windows Startup:** کارپێکردنی خۆکار لەگەڵ ویندۆز.
* **Suspend Hotkeys:** ڕاگرتنی کاتی (بۆ یارییەکان نایابە).
* **Open / Reload `config.json`:** گۆڕینی ڕێکخستنەکان بە خێرایی.

---

## 🛠️ دروستکردن لە سۆرس کۆدەوە

تەنها پێویستت بە [Rust](https://www.rust-lang.org/tools/install) هەیە:

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```

</div>

---

<div align="center" dir="rtl">

### ⭐ ئەگەر FixLang سوودی هەبوو، ئەستێرەیەک (Star) بدە بە پڕۆژەکە!

تەنها ١ چرکە دەخایەنێت و یارمەتی بەکارهێنەرانی تر دەدات.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>