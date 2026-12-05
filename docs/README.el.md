<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Γλώσσες:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · **🇬🇷 Ελληνικά** · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Σταματήστε να σβήνετε και να ξαναγράφετε. Διορθώστε τη διάταξη με ένα πλήκτρο.

**Έξυπνο, ταχύτατο φορητό εργαλείο Windows σε Rust που διορθώνει λάθος διάταξη και μετατρέπει Greeklish σε 11 γλώσσες.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Λήψη FixLang-Windows-x64.exe (Φορητό — Χωρίς Εγκατάσταση)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Αθόρυβη λειτουργία στο System Tray • ~0% CPU • 100% Open Source*

</div>

---



## 😤 Το πρόβλημα κάθε δίγλωσσου χρήστη

Γράφετε ολόκληρο μήνυμα και βλέπετε `kalhmera` αντί για `καλημερα` λόγω λάθος γλώσσας.

Το σβήσιμο χαλάει τη ροή σας, ενώ βαριές εφαρμογές τρώνε 150 MB RAM.

**Το FixLang το λύνει σε 0.1 δευτερόλεπτα:**
1. Πατήστε **`Alt + Q`** — το κείμενο διορθώνεται αμέσως **και** η γλώσσα των Windows αλλάζει αυτόματα.
2. Πατήστε **`Alt + W`** — γράψτε Greeklish (`kalimera`) και μετατρέψτε το σε Ελληνικά (Google + Offline).

---

## ✨ Γιατί FixLang;

| Χαρακτηριστικό | ⚡ FixLang (Rust) | Κοινά Εργαλεία |
| :--- | :---: | :--- |
| **Μέγεθος** | **~1.6 MB** (Ένα `.exe`) | 40 MB – 150 MB+ |
| **Εγκατάσταση** | **Όχι** (100% Portable) | Βαρύς εγκαταστάτης |
| **Αυτόματη Ανίχνευση** | **Ναι** (Windows KLIDs) | Χειροκίνητη ρύθμιση |
| **Υβριδική Μετατροπή** | **Online + Offline** | Συνήθως λείπει |
| **Αυτόματη Αλλαγή Γλώσσας** | **Ναι** (Win32 API) | Ασταθής |
| **Χρήση CPU** | **~0.0%** (Native Event Loop) | Υψηλή RAM |

---

## 🚀 Γρήγορη Εκκίνηση σε 30 Δευτερόλεπτα

1. **Κατεβάστε** το [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Κάντε διπλό κλικ** — το μπλε εικονίδιο **`F`** εμφανίζεται στο System Tray.
3. **Γράψτε** οπουδήποτε και χρησιμοποιήστε τις συντομεύσεις.

---

## ⌨️ Προεπιλεγμένες Συντομεύσεις

| Συντόμευση | Λειτουργία | Τι κάνει | Αυτόματη αλλαγή γλώσσας; |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Διόρθωση Διάταξης (Έξυπνη)** | Διορθώνει την επιλογή ή όλο το πεδίο | ✅ **Ναι** |
| `Ctrl + Alt + Q` | **Διόρθωση Διάταξης (Επιλογή)** | Διορθώνει *μόνο* το επιλεγμένο κείμενο | ❌ **Όχι** |
| `Alt + W` | **Μετατροπή Greeklish (Έξυπνη)** | Μετατρέπει Greeklish σε Ελληνικά (Online + Offline) | ✅ **Ναι** |
| `Ctrl + Alt + W` | **Μετατροπή Greeklish (Επιλογή)** | Μετατρέπει *μόνο* το επιλεγμένο κείμενο | ❌ **Όχι** |

> 💡 **Συμβουλή:** Δεξί κλικ στο εικονίδιο → **Open `config.json`** → αλλαγή συντομεύσεων → **Reload config**.

---

## 🌍 Οδηγός 11 Ενσωματωμένων Γλωσσών

Το FixLang περιλαμβάνει **11 γλώσσες**. Αλλάξτε ανά πάσα στιγμή από **Tray Icon → Active Language**.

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
<summary><b>📖 Κλικ για παραδείγματα χρήσης</b></summary>

1. **Ολόκληρη πρόταση (`Alt + Q`):** Γράψατε `kalhmera`; Πατήστε `Alt + Q` ➔ `καλημερα`.
2. **Μία λέξη (`Ctrl + Alt + Q`):** Επιλέξτε τη λέξη και πατήστε `Ctrl + Alt + Q`.
3. **Greeklish (`Alt + W`):** Γράψτε `kalimera` και πατήστε `Alt + W` ➔ `καλημέρα`.

</details>

---

## ⚙️ System Tray & Προσαρμογή

Δεξί κλικ στο **FixLang (`F`)**:

* **Active Language:** Άμεση εναλλαγή μεταξύ 11 γλωσσών.
* **Auto-Switch Windows Language:** Ενεργοποίηση/απενεργοποίηση αυτόματης αλλαγής.
* **Online Transliteration (Google):** Υβριδική ή 100% Offline λειτουργία.
* **Run at Windows Startup:** Αυτόματη εκκίνηση με τα Windows.
* **Suspend Hotkeys:** Προσωρινή παύση (ιδανικό για παιχνίδια).
* **Open / Reload `config.json`:** Άμεση επεξεργασία ρυθμίσεων.

---

## 🛠️ Μεταγλώττιση από Κώδικα

Χρειάζεστε μόνο [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ Αν το FixLang σας έσωσε έστω μία φορά, δώστε ένα Star!

Παίρνει 1 δευτερόλεπτο και βοηθά άλλους χρήστες.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>