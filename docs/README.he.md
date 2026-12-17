<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 שפות:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · **🇮🇱 עברית** · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### חכם, מהיר במיוחד ומדויק. מתקנים פריסת מקלדת בלחיצה אחת.

**כלי Windows חכם ומהיר ב-Rust שפותר אחת ולתמיד הקלדה באנגלית במקום בעברית, מחליף שפה אוטומטית ומבצע תעתיק פונטי ב-11 שפות ללא התקנה.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**הורדת FixLang-Windows-x64.exe (מוכן להרצה — ללא התקנה)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*חכם ללא הגדרות • מהירות Native מיידית • שמירה מלאה על הלוח ושפת המערכת*

</div>

---

<div dir="rtl">

## 🔍 בעיות יומיומיות ש-FixLang פותר מיד

אם אי פעם חיפשתם בגוגל פתרון לאחת מהבעיות הבאות, **FixLang** נבנה בדיוק בשבילכם:

* **תיקון טקסט שהוקלד באנגלית במקום עברית (kuo ➔ שלום):** בלי למחוק ובלי להקליד מחדש — לחיצה אחת על Alt + Q והטקסט מתוקן.
* **שכחתי להחליף שפה במקלדת ב-Windows 10 / 11:** עובד בכל תוכנה — כרום, וואטסאפ ווב, טלגרם, וורד ו-VS Code.
* **תחליף מודרני ומהיר ל-הפוך על הפוך:** מהירות Rust מיידית, ללא התקנה כבדה וללא האטת המחשב.
* **המרת הקלדה פונטית מאנגלית לעברית (shalom ➔ שלום):** מנוע היברידי המשלב Google Input Tools עם מנוע אופליין מיידי.
* **החלפת שפה אוטומטית במקלדת אחרי התיקון:** Windows עובר אוטומטית לעברית (או לאנגלית) דרך Win32 API כדי שתמשיכו להקליד ברצף.

---

## 🧠 איך FixLang עובד מאחורי הקלעים?

בכל לחיצה על קיצור המקלדת מתבצע תהליך חכם בן 5 שלבים בתוך חלקיק שנייה:

* **1. זיהוי שפה אוטומטי (Windows KLIDs):** בהפעלה הראשונה הכלי קורא את שפות המקלדת המותקנות ב-Windows ומגדיר אוטומטית את שפת העבודה שלכם.
* **2. לכידת טקסט חכמה ושמירה על הלוח (Clipboard):** במצב חכם (Alt + Q / Alt + W) הטקסט המסומן (או כל שדה ההקלדה) נקלט בבטחה מבלי לפגוע בתוכן הלוח הקיים.
* **3. מנוע המרה כפול וחכם:** Alt + Q ממפה מקשים דו-כיוונית עם התאמה מלאה ל-Shift ול-CapsLock. הקיצור Alt + W ממיר תעתיק פונטי דרך **מנוע היברידי** (Google אונליין עם timeout של 1.5 שניות + גיבוי אופליין מיידי).
* **4. הגנת טוקנים חכמה (Token Protection):** קישורים (URLs) וכתובות מייל נשמרים שלמים בתוך משפטים דו-לשוניים.
* **5. החלפה מיידית ושינוי שפת מערכת (Win32 API):** הטקסט המתוקן מוחלף במקום ושפת המקלדת ב-Windows מתחלפת אוטומטית.

---

## ✨ למה FixLang?

| תכונה | ⚡ FixLang (Rust) | כלים רגילים |
| :--- | :---: | :--- |
| **חוכמה ומהירות** | **מהירות Rust מיידית** (<0.1 שנייה) | איטיים ועם השהיה |
| **זיהוי שפה אוטומטי** | **כן** (Windows KLIDs) | הגדרה ידנית |
| **תעתיק פונטי היברידי** | **אונליין (Google) + אופליין** | לרוב חסר |
| **החלפת שפה אוטומטית** | **Win32 API מדויק ויציב** | לא עקבי |
| **ניידות וגודל** | **קובץ יחיד ~1.6 MB** (ללא התקנה) | מתקין כבד 40–150 MB |
| **צריכת משאבים ברקע** | **~0.0% CPU** (Native Event Loop) | צריכת זיכרון גבוהה |

---

## 🚀 התחלה מהירה ב-30 שניות

1. **הורידו** את [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **לחצו פעמיים** להפעלה — אייקון **`F`** הכחול יופיע ליד השעון ויזהה את השפה אוטומטית.
3. **התחילו להקליד** בכל תוכנה והשתמשו בקיצורים למטה.

---

## ⌨️ קיצורי מקלדת

| קיצור | מצב | פעולה | החלפת שפה אוטומטית? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **תיקון פריסה (חכם)** | מתקן טקסט מסומן או את כל השדה | ✅ **כן** |
| `Ctrl + Alt + Q` | **תיקון פריסה (בחירה)** | מתקן *רק* את הטקסט המסומן | ❌ **לא** |
| `Alt + W` | **תעתיק (חכם)** | ממיר אותיות לטיניות לעברית (Google + אופליין) | ✅ **כן** |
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

1. **משפט שלם (`Alt + Q`):** הקלדתם `akuo`? לחצו `Alt + Q` ➔ `שלום` והחלפת שפה אוטומטית לעברית.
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