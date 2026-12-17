<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Sprachen:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · **🇩🇪 Deutsch** · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Smart. Blitzschnell. Makellos. Tastaturlayout mit einem Tastendruck korrigieren.

**Ein intelligentes, sofort reagierendes Windows-Tool in Rust, das falsch getippte Layouts (QWERTZ ↔ QWERTY) korrigiert, die Systemsprache umschaltet und 11 Sprachen beherrscht.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**FixLang-Windows-x64.exe herunterladen (Sofort startklar — Portabel)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Zero-Config Intelligenz • Sofortige Native-Geschwindigkeit • Sauberes Clipboard-Handling*

</div>

---



## 🔍 Typische Probleme, die FixLang sofort löst

Wenn du bei Google schon einmal nach einem dieser Windows-Probleme gesucht hast, ist **FixLang** genau dein Werkzeug:

* **Falsch getipptes Tastaturlayout korrigieren ohne neu zu schreiben (zour ➔ your, Y/Z vertauscht):** ein Druck auf Alt + Q korrigiert den gesamten Text sofort.
* **Tastatur auf Englisch (QWERTY) statt Deutsch (QWERTZ) verstellt:** funktioniert überall — in Chrome, Word, Teams, Discord, Telegram und VS Code.
* **Tastatursprache in Windows 10 / 11 vergessen umzustellen:** FixLang korrigiert nicht nur den Text, sondern wechselt per Win32 API auch automatisch das Windows-Layout.
* **Schlanke Alternative zu schweren Layout-Switchern:** keine Verzögerung, keine störenden Popups, volle Kontrolle per Tastenkürzel.
* **Hybride phonetische Umwandlung (Online + Offline) für 11 Sprachen:** perfekt für mehrsprachige Nutzer, Entwickler und Übersetzer.

---

## 🧠 Wie FixLang unter der Haube funktioniert

Bei jedem Tastendruck durchläuft FixLang in unter 0,1 Sekunden eine präzise 5-stufige Rust-Pipeline:

* **1. Automatische Spracherkennung (Windows KLIDs):** Beim Start liest FixLang die installierten Windows-Tastaturlayouts automatisch aus — ganz ohne Einrichtung.
* **2. Intelligente Texterfassung & Zwischenablage-Schutz:** Im Smart-Modus (Alt + Q / Alt + W) wird die Markierung oder das gesamte Eingabefeld erfasst, während deine bestehende Zwischenablage geschützt bleibt.
* **3. Duale Konvertierungs-Engine:** Alt + Q nutzt bidirektionales Tasten-Mapping inkl. Shift, CapsLock und Umlauten (QWERTZ ↔ QWERTY). Alt + W nutzt eine **hybride Transliterations-Engine** (Google 1.5s + sofortiger Offline-Fallback).
* **4. Intelligenter Token-Schutz (Token Protection):** URLs, E-Mail-Adressen und spezielle Tokens bleiben in gemischten Sätzen unversehrt.
* **5. Sofortige Ersetzung & Win32 Auto-Sprachwechsel:** Der korrigierte Text wird direkt eingefügt und Windows wechselt automatisch ins richtige Tastaturlayout.

---

## ✨ Warum FixLang?

| Funktion | ⚡ FixLang (Rust) | Übliche Tools |
| :--- | :---: | :--- |
| **Intelligenz & Tempo** | **Natives Rust** (<0,1 Sek.) | Träge Hooks |
| **Auto-Erkennung** | **Ja** (Windows KLIDs) | Manuelle Einrichtung |
| **Hybride Transliteration** | **Online (Google) + Offline** | Meist fehlend |
| **Auto-Sprachwechsel** | **Zuverlässige Win32 API** | Unzuverlässig |
| **Portabilität** | **Eine .exe ~1.6 MB** (Keine Installation) | 40–150 MB+ Installer |
| **Hintergrundlast** | **~0.0% CPU** (Native Event Loop) | Hoher RAM-Verbrauch |

---

## 🚀 30-Sekunden-Schnellstart

1. [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) **herunterladen**.
2. **Doppelklicken** — das blaue **`F`**-Symbol erscheint im System Tray und erkennt deine Sprache.
3. Überall **tippen** und die folgenden Kürzel nutzen.

---

## ⌨️ Standard-Tastenkürzel

| Kürzel | Modus | Funktion | Auto-Sprachwechsel? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Layout-Fix (Smart)** | Korrigiert Auswahl oder das gesamte Feld | ✅ **Ja** |
| `Ctrl + Alt + Q` | **Layout-Fix (Auswahl)** | Korrigiert *nur* den markierten Text | ❌ **Nein** |
| `Alt + W` | **Transliteration (Smart)** | Wandelt phonetischen Text um (Google + Offline) | ✅ **Ja** |
| `Ctrl + Alt + W` | **Transliteration (Auswahl)** | Wandelt *nur* die Auswahl um | ❌ **Nein** |

> 💡 **Tipp:** Rechtsklick auf das Tray-Symbol → **Open `config.json`** → anpassen → **Reload config**.

---

## 🌍 Alle 11 integrierten Sprachen

FixLang enthält **11 Sprachen**. Wechsel jederzeit über **Tray Icon → Active Language**.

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
<summary><b>📖 Klicken für Schritt-für-Schritt-Beispiele</b></summary>

1. **Ganzer Satz (`Alt + Q`):** `zour` ➔ `your` inkl. automatischem Windows-Sprachwechsel.
2. **Einzelnes Wort (`Ctrl + Alt + Q`):** Markiere nur das Wort und drücke `Ctrl + Alt + Q`.
3. **Phonetisch (`Alt + W`):** Sofortige Online- + Offline-Umwandlung.

</details>

---

## ⚙️ System Tray & Anpassung

Rechtsklick auf **FixLang (`F`)**:

* **Active Language:** Sofortiger Wechsel zwischen 11 Sprachen.
* **Auto-Switch Windows Language:** Automatischen Sprachwechsel umschalten.
* **Online Transliteration (Google):** Hybrid oder 100% Offline.
* **Run at Windows Startup:** Autostart mit Windows (`HKCU`).
* **Suspend Hotkeys:** Kürzel pausieren (ideal für Spiele).
* **Open / Reload `config.json`:** Live-Konfiguration.

---

## 🛠️ Aus dem Quellcode bauen

Du brauchst nur [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ Wenn FixLang dir geholfen hat, gib dem Projekt einen Star!

Dauert 1 Sekunde und hilft anderen Nutzern.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>