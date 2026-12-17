<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Γλώσσες:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · **🇬🇷 Ελληνικά** · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Έξυπνο. Αστραπιαίο. Άψογο. Διορθώστε τη διάταξη πληκτρολογίου με ένα πλήκτρο.

**Ένα έξυπνο, ταχύτατο εργαλείο Windows σε Rust που διορθώνει άμεσα κείμενο γραμμένο σε λάθος γλώσσα, αλλάζει αυτόματα το πληκτρολόγιο και μετατρέπει Greeklish σε Ελληνικά σε 11 γλώσσες.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Λήψη FixLang-Windows-x64.exe (Έτοιμο για χρήση — Χωρίς εγκατάσταση)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Μηδενική ρύθμιση • Αστραπιαία ταχύτητα Native • Άψογη διαχείριση προχείρου & γλώσσας*

</div>

---



## 🔍 Καθημερινά προβλήματα που λύνει το FixLang

Αν έχετε ψάξει στο Google για κάποιο από τα παρακάτω, το **FixLang** φτιάχτηκε ακριβώς για εσάς:

* **Διόρθωση κειμένου που γράφτηκε στα αγγλικά αντί για ελληνικά (kalhmera ➔ καλημερα):** χωρίς σβήσιμο και ξαναγράψιμο, με ένα μόνο Alt + Q.
* **Ξέχασα να αλλάξω γλώσσα στο πληκτρολόγιο στα Windows 10 / 11:** λειτουργεί άμεσα σε Chrome, Word, Messenger, Viber, Telegram και VS Code.
* **Μετατροπή Greeklish σε Ελληνικά με ένα πλήκτρο (kalimera ➔ καλημέρα):** υβριδική μηχανή με Google Input Tools και άμεση offline λειτουργία.
* **Αυτόματη αλλαγή γλώσσας πληκτρολογίου στα Windows:** μετά τη διόρθωση, τα Windows γυρίζουν αυτόματα στα Ελληνικά μέσω Win32 API.
* **Έξυπνη διαχείριση τελικού σίγμα (ς) και κεφαλαίων:** ακριβής μετατροπή χωρίς λάθη στη ροή του κειμένου.

---

## 🧠 Πώς λειτουργεί το FixLang εσωτερικά

Κάθε φορά που πατάτε τη συντόμευση, εκτελείται μια έξυπνη διαδικασία 5 βημάτων σε λιγότερο από 0.1 δευτερόλεπτα:

* **1. Αυτόματη ανίχνευση γλώσσας (Windows KLIDs):** στην εκκίνηση διαβάζει τις εγκατεστημένες διατάξεις των Windows και επιλέγει αυτόματα τη γλώσσα σας.
* **2. Έξυπνη ανάγνωση κειμένου & ασφάλεια προχείρου:** στη λειτουργία Smart (Alt + Q / Alt + W) διορθώνει το επιλεγμένο κείμενο ή ολόκληρο το πεδίο, προστατεύοντας το πρόχειρό σας.
* **3. Διπλή έξυπνη μηχανή μετατροπής:** το Alt + Q κάνει αμφίδρομη αντιστοίχιση πλήκτρων (με κανόνες τελικού σίγμα ς, Shift & CapsLock). Το Alt + W μετατρέπει Greeklish μέσω **υβριδικής μηχανής** (Google 1.5s + άμεσο offline fallback).
* **4. Προστασία ειδικών στοιχείων (Token Protection):** σύνδεσμοι (URLs) και emails παραμένουν ανέπαφα μέσα σε δίγλωσσες προτάσεις.
* **5. Άμεση αντικατάσταση & αυτόματη αλλαγή γλώσσας (Win32 API):** το διορθωμένο κείμενο τοποθετείται ακαριαία και η γλώσσα των Windows αλλάζει αυτόματα.

---

## ✨ Γιατί να επιλέξετε το FixLang;

| Χαρακτηριστικό | ⚡ FixLang (Rust) | Κοινά Εργαλεία |
| :--- | :---: | :--- |
| **Ταχύτητα & Ακρίβεια** | **Native Rust** (<0.1 δευτ.) | Καθυστερήσεις |
| **Αυτόματη Ανίχνευση** | **Ναι** (Windows KLIDs) | Χειροκίνητη ρύθμιση |
| **Υβριδικά Greeklish** | **Online (Google) + Offline** | Συνήθως λείπει |
| **Αυτόματη Αλλαγή Γλώσσας** | **Αξιόπιστο Win32 API** | Ασταθής |
| **Φορητότητα & Μέγεθος** | **Ένα .exe ~1.6 MB** (Χωρίς εγκατάσταση) | Βαρύς εγκαταστάτης 40–150 MB |
| **Χρήση πόρων στο παρασκήνιο** | **~0.0% CPU** (Native Event Loop) | Υψηλή κατανάλωση RAM |

---

## 🚀 Γρήγορη Εκκίνηση σε 30 Δευτερόλεπτα

1. **Κατεβάστε** το [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Κάντε διπλό κλικ** — το μπλε εικονίδιο **`F`** εμφανίζεται στο System Tray.
3. **Γράψτε** οπουδήποτε και χρησιμοποιήστε τις παρακάτω συντομεύσεις.

---

## ⌨️ Προεπιλεγμένες Συντομεύσεις

| Συντόμευση | Λειτουργία | Τι κάνει | Αυτόματη αλλαγή γλώσσας; |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Διόρθωση Διάταξης (Έξυπνη)** | Διορθώνει την επιλογή ή όλο το πεδίο | ✅ **Ναι** |
| `Ctrl + Alt + Q` | **Διόρθωση Διάταξης (Επιλογή)** | Διορθώνει *μόνο* το επιλεγμένο κείμενο | ❌ **Όχι** |
| `Alt + W` | **Μετατροπή Greeklish (Έξυπνη)** | Μετατρέπει Greeklish σε Ελληνικά (Google + Offline) | ✅ **Ναι** |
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

1. **Ολόκληρη πρόταση (`Alt + Q`):** Γράψατε `kalhmera`; Πατήστε `Alt + Q` ➔ `καλημερα` + αυτόματη αλλαγή γλώσσας.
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

Παίρνει 1 δευτερόλεπτο και βοηθά άλλους χρήστες να το βρουν.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>