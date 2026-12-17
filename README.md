<div align="center">

<img src="assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Languages:** **🇬🇧 English** · [🇮🇷 فارسی](docs/README.fa.md) · [🇸🇦 العربية](docs/README.ar.md) · [🇷🇺 Русский](docs/README.ru.md) · [🇮🇱 עברית](docs/README.he.md) · [🇬🇷 Ελληνικά](docs/README.el.md) · [🇮🇳 हिन्दी](docs/README.hi.md) · [🇫🇷 Français](docs/README.fr.md) · [🇩🇪 Deutsch](docs/README.de.md) · [🇹🇷 Türkçe](docs/README.tr.md) · [🇺🇦 Українська](docs/README.uk.md) · [🇮🇶 کوردی](docs/README.ckb.md)

# ⚡ FixLang

### Smart. Blazing-Fast. Flawless. Fix Mistyped Keyboard Layouts in One Keystroke.

**An intelligent, zero-friction Windows utility engineered in Rust to permanently solve bilingual typing errors—combining instant keyboard layout correction, smart OS language switching, and hybrid phonetic transliteration across 11 languages.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Download FixLang-Windows-x64.exe (Ready to Run — No Install)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Zero-Config Intelligence • Instant Native Speed • Flawless Clipboard & Layout Handling*

</div>

---



## 🔍 Problems FixLang Solves Instantly

If you have ever searched Google for any of these everyday Windows typing headaches, FixLang was built specifically for you:

* **Forgot to switch keyboard language in Windows 10 / 11:** Fix text typed in the wrong keyboard layout (sghl ➔ سلام, ghbdtn ➔ привет, kuo ➔ שלום) without deleting and retyping.
* **Convert mistyped English letters to your native language in one keystroke:** Works seamlessly inside Chrome, Telegram, Word, VS Code, Discord, and any Windows app.
* **Fast, modern alternative to Punto Switcher and heavy layout fixers:** Zero bloat, native Rust speed, no intrusive popups, and full user control via hotkeys.
* **Type phonetically (Finglish, Arabizi, Translit, Greeklish, Hinglish) and convert instantly:** Hybrid Google Input Tools + built-in offline fallback engine.
* **Auto-switch Windows keyboard layout after fixing text:** Eliminates the loop of fixing your sentence only to keep typing in the wrong language again.

---

## 🧠 How FixLang Works Under the Hood

FixLang is engineered to feel invisible yet instantaneous. Every time you press a shortcut, a 5-stage native pipeline completes in milliseconds:

* **1. Zero-Config Language Detection (Windows KLIDs):** On launch, FixLang inspects your installed Windows Keyboard Layout IDs (KLIDs) and automatically selects your active bilingual pair—no manual setup required.
* **2. Smart Capture & Clipboard Preservation:** In Smart mode (Alt + Q / Alt + W), FixLang detects whether you highlighted specific text or left the cursor in a field (capturing the line/field safely), while preserving your existing clipboard content.
* **3. Dual Intelligent Conversion Engine:** Alt + Q runs a bidirectional physical key-mapping engine with full **Shift, CapsLock, ZWNJ, ligature, and final-letter** awareness. Alt + W routes phonetic Latin text through a **Hybrid Transliteration Engine** (fast 1.5s Google Input Tools online lookup with an instant 100% offline rule-based fallback).
* **4. Smart Token Protection:** Technical tokens such as URLs, email addresses, and special sequences are handled cleanly so your mixed bilingual sentences stay intact.
* **5. Instant In-Place Replacement & Win32 Auto-Switch:** The corrected text replaces the mistyped text immediately, and in Smart mode FixLang calls the native **Win32 API** to switch your Windows keyboard language so your very next keystroke is already in the right language.

---

## ✨ Why Choose FixLang?

| Capability | ⚡ FixLang (Rust) | Typical Layout Fixers |
| :--- | :---: | :--- |
| **Core Intelligence & Speed** | **Instant Native Rust** (<0.1s response) | Slow / Laggy hooks |
| **Zero-Config Setup** | **Automatic** (Reads Windows KLIDs) | Manual configuration |
| **Hybrid Phonetic Transliteration** | **Online (Google) + Instant Offline** | Missing or Online-Only |
| **Smart Auto Language Switch** | **Reliable Native Win32 API** | Inconsistent / Buggy |
| **Portability & Footprint** | **Single ~1.6 MB .exe** (No Install) | 40 MB – 150 MB+ Installer |
| **Background Resource Usage** | **~0.0% CPU** (Native Event Loop) | Heavy Polling & High RAM |

---

## 🚀 30-Second Quick Start

1. **Download** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Double-click** to run. FixLang sits quietly in your **System Tray** (blue **`F`** icon near the clock) and automatically detects your installed Windows language.
3. **Type anywhere** (Chrome, Telegram, VS Code, Word, Notepad) and press the hotkeys below whenever your layout is wrong.

---

## ⌨️ Default Hotkeys

| Hotkey | Mode | What It Does | Auto-Switches Windows Language? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Layout Fix (Smart)** | Fixes selected text (or the entire input field if nothing is selected) | ✅ **Yes** |
| `Ctrl + Alt + Q` | **Layout Fix (Selection)** | Fixes *only* the highlighted text | ❌ **No** (keeps current layout) |
| `Alt + W` | **Transliteration (Smart)** | Converts phonetic Latin text to native script (Google 1.5s timeout + instant offline fallback) | ✅ **Yes** |
| `Ctrl + Alt + W` | **Transliteration (Selection)** | Converts *only* the highlighted phonetic text | ❌ **No** |

> 💡 **Pro Tip:** Want custom shortcuts? Right-click the tray icon → **Open `config.json`** → edit any hotkey → click **Reload config**.

---

## 🌍 Complete 11-Language Reference

FixLang ships with **11 built-in languages** compiled directly into the engine. Switch anytime via **Tray Icon → Active Language**.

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
<summary><b>📖 Click to view step-by-step usage examples</b></summary>

1. **Fix an Entire Mistyped Sentence (`Alt + Q`):** Typed `sghl o,fd?` instead of Persian? Press `Alt + Q` without selecting anything ➔ converts to `سلام خوبی؟` and switches Windows to Persian.
2. **Fix a Single Word (`Ctrl + Alt + Q`):** Typed `Hello ghbdtn world`? Highlight `ghbdtn` and press `Ctrl + Alt + Q` ➔ `Hello привет world` while keeping English active.
3. **Phonetic Typing (`Alt + W`):** Type `salam chetori`, `privet`, or `namaste` and press `Alt + W` ➔ instant Hybrid Online + Offline conversion.

</details>

---

## ⚙️ System Tray & Customization

Right-click the **FixLang (`F`)** icon in your System Tray to control every setting live:

* **Active Language:** Instantly switch between all 11 built-in languages.
* **Auto-Switch Windows Language:** Toggle automatic Win32 keyboard layout switching on/off.
* **Online Transliteration (Google):** Switch between Hybrid (Online + Offline) and 100% Offline mode.
* **Run at Windows Startup:** One-click Windows Registry (`HKCU`) startup toggle.
* **Suspend Hotkeys:** Temporarily pause shortcuts (ideal for gaming or full-screen apps).
* **Open / Reload `config.json`:** Customize hotkeys in `AppData\Roaming\FixLang\config.json` and apply them live.

---

## 🛠️ Build from Source

Want to inspect the source code or compile it yourself? You only need [Rust](https://www.rust-lang.org/tools/install):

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