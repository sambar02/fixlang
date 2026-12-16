<div align="center">

<img src="assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Languages:** **🇬🇧 English** · [🇮🇷 فارسی](docs/README.fa.md) · [🇸🇦 العربية](docs/README.ar.md) · [🇷🇺 Русский](docs/README.ru.md) · [🇮🇱 עברית](docs/README.he.md) · [🇬🇷 Ελληνικά](docs/README.el.md) · [🇮🇳 हिन्दी](docs/README.hi.md) · [🇫🇷 Français](docs/README.fr.md) · [🇩🇪 Deutsch](docs/README.de.md) · [🇹🇷 Türkçe](docs/README.tr.md) · [🇺🇦 Українська](docs/README.uk.md) · [🇮🇶 کوردی](docs/README.ckb.md)

# ⚡ FixLang

### Stop Deleting & Retyping. Fix Mistyped Keyboard Layouts in One Keystroke.

**A blazing-fast, smart portable Windows utility written in Rust that instantly fixes wrong keyboard layouts and converts phonetic text across 11 languages—with zero setup.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Download FixLang-Windows-x64.exe (Portable — No Install Required)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Runs silently in your System Tray • Near-zero CPU usage • 100% Open Source*

</div>

---



## 😤 The Problem Every Bilingual Typist Knows

You type an entire message, look up at the screen, and see `sghl`, `ghbdtn`, or `akuo` because your keyboard was on the wrong language.

Deleting and retyping breaks your flow. Heavy background apps eat 150 MB of RAM just to sit in your tray.

**FixLang solves this in 0.1 seconds:**
1. Press **`Alt + Q`** — your text is instantly fixed **and** your Windows keyboard layout automatically switches so you can keep typing seamlessly.
2. Press **`Alt + W`** — type phonetically in Latin letters (e.g., `salam chetori`, `privet`, `namaste`) and convert it directly into native script using hybrid **Online (Google) + Instant Offline** transliteration.

---

## ✨ Why Choose FixLang?

| Feature | ⚡ FixLang (Rust) | Typical Layout Fixers |
| :--- | :---: | :--- |
| **Executable Size** | **~1.6 MB** (Single `.exe`) | 40 MB – 150 MB+ |
| **Installation Required** | **No** (100% Portable) | Heavy Installer |
| **Zero-Config Auto-Detection** | **Yes** (Reads Windows KLIDs) | Manual Setup |
| **Hybrid Phonetic Transliteration** | **Online + Offline Fallback** | Usually Missing or Online-Only |
| **Smart Auto Language Switch** | **Yes** (Win32 API) | Inconsistent |
| **Background CPU Usage** | **~0.0%** (Native Event Loop) | Polling / High RAM |

---

## 🚀 30-Second Quick Start

1. **Download** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Double-click** to run. FixLang minimizes directly to your **System Tray** (blue **`F`** icon near the clock) and automatically detects your installed Windows language.
3. **Start typing** anywhere (Chrome, Telegram, VS Code, Word, Notepad) and use the hotkeys below.

---

## ⌨️ Default Hotkeys

| Hotkey | Mode | What It Does | Auto-Switches Windows Language? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Layout Fix (Smart)** | Fixes selected text (or the entire input field if nothing is selected) | ✅ **Yes** |
| `Ctrl + Alt + Q` | **Layout Fix (Selection)** | Fixes *only* the highlighted text | ❌ **No** (keeps current layout) |
| `Alt + W` | **Transliteration (Smart)** | Converts phonetic Latin text to native script (online w/ 1.5s timeout + offline fallback) | ✅ **Yes** |
| `Ctrl + Alt + W` | **Transliteration (Selection)** | Converts *only* the highlighted phonetic text | ❌ **No** |

> 💡 **Pro Tip:** Don't like the default shortcuts? Right-click the tray icon → **Open `config.json`** → change any hotkey → click **Reload config**.

---

## 🌍 Complete 11-Language Tutorial

FixLang ships with **11 built-in languages** compiled directly into the binary. Switch between them anytime via **Tray Icon → Active Language**.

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
<summary><b>📖 Click to view step-by-step usage examples for each mode</b></summary>

1. **Entire Mistyped Sentence (`Alt + Q`):** Typed `sghl o,fd?` instead of Persian? Press `Alt + Q` without selecting anything ➔ converts to `سلام خوبی؟` and switches Windows to Persian.
2. **Single Word (`Ctrl + Alt + Q`):** Typed `Hello ghbdtn world`? Highlight `ghbdtn` and press `Ctrl + Alt + Q` ➔ `Hello привет world` while keeping English active.
3. **Phonetic Typing (`Alt + W`):** Type `salam chetori`, `privet`, or `namaste` and press `Alt + W` ➔ instant Google + Offline conversion.

</details>

---

## ⚙️ System Tray & Customization

Right-click the **FixLang (`F`)** icon in your System Tray to control everything without touching a terminal:

* **Active Language:** Instantly switch between any of the 11 built-in languages.
* **Auto-Switch Windows Language:** Toggle automatic Win32 keyboard layout switching on/off.
* **Online Transliteration (Google):** Toggle between Hybrid (Online + Offline) and 100% Offline mode.
* **Run at Windows Startup:** One-click Windows Registry (`HKCU`) startup toggle.
* **Suspend Hotkeys:** Temporarily pause all shortcuts (great for gaming or full-screen apps).
* **Open / Reload `config.json`:** Customize hotkeys and preferences in `AppData\Roaming\FixLang\config.json` and apply them live.

---

## 🛠️ Build from Source

Want to inspect the code or compile it yourself? You only need [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ If FixLang saved you from retyping even once, consider giving it a Star!

It takes 1 second and helps other bilingual users discover the project.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>

## What's New in v0.3.0
- **Native Dashboard & Close-to-Tray:** Open FixLang to manage languages, keyboard variants, toggles, and shortcuts in one clean window; closing it keeps FixLang active in the System Tray.
- **Smart Suggestion Popup:** Detects mistyped words across all 11 languages and shows a non-intrusive floating pill next to the cursor to fix with one click.
- **Keyboard Variants:** Supports sub-layouts including Persian Standard (`00050429`) / Legacy (`00000429`), Turkish F / Q, Arabic 102 / 101, and English UK / US.
- **Last-Word Fix (`Shift + Alt + Q`):** Fix only the last word without touching the rest of your text.
- **Web & App Dual Search SDK (`web/fixlang-sdk.js` + `crates/fixlang-web`):** Bring FixLang's mistype detection and White-Hat Search Alias Generator directly to websites and apps. Open `web/index.html` to try the live demo.
