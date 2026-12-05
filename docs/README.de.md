<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Sprachen:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · **🇩🇪 Deutsch** · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Schluss mit Löschen und Neutippen. Tastaturlayout mit einem Tastendruck korrigieren.

**Ultraschnelles, portables Windows-Tool in Rust für sofortige Layout-Korrektur (QWERTZ ↔ QWERTY) und Transliteration in 11 Sprachen.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**FixLang-Windows-x64.exe herunterladen (Portabel — Keine Installation)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Läuft leise im System Tray • ~0% CPU • 100% Open Source*

</div>

---



## 😤 Das Problem jedes zweisprachigen Nutzers

Man tippt eine ganze Nachricht und sieht `zour` oder `ghbdtn`, weil die falsche Sprache aktiv war.

Löschen unterbricht den Arbeitsfluss, und schwere Tools verbrauchen 150 MB RAM.

**FixLang löst das in 0,1 Sekunden:**
1. Drücke **`Alt + Q`** — der Text wird sofort korrigiert **und** Windows wechselt automatisch die Sprache.
2. Drücke **`Alt + W`** — phonetischer Text wird hybrid (**Google + Offline**) umgewandelt.

---

## ✨ Warum FixLang?

| Funktion | ⚡ FixLang (Rust) | Übliche Tools |
| :--- | :---: | :--- |
| **Dateigröße** | **~1.6 MB** (Eine `.exe`) | 40 MB – 150 MB+ |
| **Installation** | **Nein** (100% Portabel) | Großer Installer |
| **Auto-Erkennung** | **Ja** (Windows KLIDs) | Manuelle Einrichtung |
| **Hybride Transliteration** | **Online + Offline** | Meist fehlend |
| **Auto-Sprachwechsel** | **Ja** (Win32 API) | Unzuverlässig |
| **CPU-Auslastung** | **~0.0%** (Native Event Loop) | Hoher RAM-Verbrauch |

---

## 🚀 30-Sekunden-Schnellstart

1. [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) **herunterladen**.
2. **Doppelklicken** — das blaue **`F`**-Symbol erscheint im System Tray.
3. Überall **tippen** und die folgenden Kürzel nutzen.

---

## ⌨️ Standard-Tastenkürzel

| Kürzel | Modus | Funktion | Auto-Sprachwechsel? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Layout-Fix (Smart)** | Korrigiert Auswahl oder das gesamte Feld | ✅ **Ja** |
| `Ctrl + Alt + Q` | **Layout-Fix (Auswahl)** | Korrigiert *nur* den markierten Text | ❌ **Nein** |
| `Alt + W` | **Transliteration (Smart)** | Wandelt phonetischen Text um (Online + Offline) | ✅ **Ja** |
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

1. **Ganzer Satz (`Alt + Q`):** `zour` ➔ `your` inkl. automatischem Sprachwechsel.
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