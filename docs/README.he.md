<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 שפות:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · **🇮🇱 עברית** · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### הפסיקו למחוק ולהקליד מחדש. תקנו פריסת מקלדת בלחיצה אחת.

**כלי Windows מהיר וחכם ב-Rust לתיקון מיידי של הקלדה בשפה הלא נכונה ותעתיק פונטי ב-11 שפות ללא התקנה.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**הורדת FixLang-Windows-x64.exe (נייד — ללא התקנה)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*פועל בשקט במגש המערכת • צריכת CPU אפסית • קוד פתוח 100%*

</div>

---

<div dir="rtl">

## 😤 הבעיה שכל משתמש דו-לשוני מכיר

הקלדתם הודעה שלמה וגיליתם `akuo` או `sghl` כי המקלדת הייתה על השפה הלא נכונה.

מחיקה והקלדה מחדש שוברות את הריכוז, ותוכנות כבדות צורכות 150MB RAM.

**FixLang פותר את זה ב-0.1 שנייה:**
1. לחצו **`Alt + Q`** — הטקסט מתוקן מיידית **וגם** שפת ה-Windows מתחלפת אוטומטית.
2. לחצו **`Alt + W`** — הקלידו פונטית (`shalom`) והמירו לעברית (Google + אופליין מיידי).

---

## ✨ למה FixLang?

| תכונה | ⚡ FixLang (Rust) | כלים רגילים |
| :--- | :---: | :--- |
| **גודל קובץ** | **~1.6 MB** (קובץ `.exe` יחיד) | 40 MB – 150 MB+ |
| **התקנה** | **ללא** (100% נייד) | מתקין כבד |
| **זיהוי שפה אוטומטי** | **כן** (Windows KLIDs) | הגדרה ידנית |
| **תעתיק היברידי** | **אונליין + אופליין** | לרוב חסר |
| **החלפת שפה אוטומטית** | **כן** (Win32 API) | לא עקבי |
| **צריכת CPU** | **~0.0%** (Native Event Loop) | צריכת זיכרון גבוהה |

---

## 🚀 התחלה מהירה ב-30 שניות

1. **הורידו** את [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **לחצו פעמיים** להפעלה — אייקון **`F`** יופיע ליד השעון ויזהה את השפה אוטומטית.
3. **התחילו להקליד** בכל תוכנה והשתמשו בקיצורים למטה.

---

## ⌨️ קיצורי מקלדת

| קיצור | מצב | פעולה | החלפת שפה אוטומטית? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **תיקון פריסה (חכם)** | מתקן טקסט מסומן או את כל השדה | ✅ **כן** |
| `Ctrl + Alt + Q` | **תיקון פריסה (בחירה)** | מתקן *רק* את הטקסט המסומן | ❌ **לא** |
| `Alt + W` | **תעתיק (חכם)** | ממיר אותיות לטיניות לעברית (אונליין + אופליין) | ✅ **כן** |
| `Ctrl + Alt + W` | **תעתיק (בחירה)** | ממיר *רק* את הטקסט המסומן | ❌ **לא** |

> 💡 **טיפ:** קליק ימני על האייקון ← **Open `config.json`** לשינוי קיצורים ← **Reload config**.

---

## 🌍 11 שפות מובנות

FixLang כולל **11 שפות מובנות**. החליפו בכל עת דרך **Tray Icon ← Active Language**.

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
<summary><b>📖 לחצו לצפייה בדוגמאות שימוש</b></summary>

1. **משפט שלם (`Alt + Q`):** הקלדתם `akuo`? לחצו `Alt + Q` ➔ `שלום` והחלפה לעברית.
2. **מילה אחת (`Ctrl + Alt + Q`):** סמנו רק את המילה השגויה ולחצו `Ctrl + Alt + Q`.
3. **תעתיק (`Alt + W`):** הקלידו `shalom` ולחצו `Alt + W` ➔ `שלום`.

</details>

---

## ⚙️ מגש המערכת והתאמה אישית

קליק ימני על אייקון **FixLang (`F`)**:

* **Active Language:** מעבר מיידי בין 11 שפות.
* **Auto-Switch Windows Language:** הפעלה/כיבוי של החלפת שפה אוטומטית.
* **Online Transliteration (Google):** מעבר בין מצב היברידי לאופליין מלא.
* **Run at Windows Startup:** הפעלה אוטומטית עם Windows.
* **Suspend Hotkeys:** השהיה זמנית (מעולה למשחקים).
* **Open / Reload `config.json`:** עריכת הגדרות בזמן אמת.

---

## 🛠️ בנייה מקוד מקור

נדרש רק [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```

</div>

---

<div align="center" dir="rtl">

### ⭐ אם FixLang חסך לכם הקלדה מחדש, תנו Star!

זה לוקח שנייה ועוזר למשתמשים אחרים למצוא את הפרויקט.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>