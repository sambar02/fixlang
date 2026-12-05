<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 اللغات:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · **🇸🇦 العربية** · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### توقف عن المسح وإعادة الكتابة. أصلح تخطيط لوحة المفاتيح بضغطة زر واحدة.

**أداة ويندوز ذكية، فائقة السرعة ومحمولة مكتوبة بلغة Rust لإصلاح أخطاء الكتابة وتحويل النص الصوتي (الفرانكو) عبر 11 لغة بدون أي إعداد.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**تحميل FixLang-Windows-x64.exe (محمول — بدون تثبيت)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*يعمل بصمت في شريط المهام • استهلاك معالج شبه معدوم • مفتوح المصدر 100%*

</div>

---

<div dir="rtl">

## 😤 المشكلة التي يعرفها كل كاتب ثنائي اللغة

تكتب رسالة كاملة ثم تنظر للشاشة فتجد `sghl` أو `ghbdtn` لأن لوحة المفاتيح كانت على اللغة الخطأ.

المسح وإعادة الكتابة يشتت تركيزك، والبرامج الثقيلة تستهلك 150 ميجابايت من الذاكرة.

**FixLang يحل المشكلة في 0.1 ثانية:**
1. اضغط **`Alt + Q`** — يُصلح النص فوراً **ويُبدّل** لغة ويندوز تلقائياً لتكمل الكتابة بسلاسة.
2. اضغط **`Alt + W`** — اكتب باللاتينية (`marhaba`) وحوّلها فوراً للعربية عبر التحويل الهجين (**Google أونلاين + أوفلاين فوري**).

---

## ✨ لماذا تختار FixLang؟

| الميزة | ⚡ FixLang (Rust) | الأدوات التقليدية |
| :--- | :---: | :--- |
| **حجم الملف** | **~1.6 MB** (ملف `.exe` واحد) | 40 MB – 150 MB+ |
| **يحتاج تثبيت؟** | **لا** (محمول 100%) | مثبّت ثقيل |
| **اكتشاف تلقائي للغة** | **نعم** (قراءة Windows KLIDs) | إعداد يدوي |
| **تحويل صوتي هجين** | **أونلاين + أوفلاين فوري** | غير موجود أو أونلاين فقط |
| **تبديل تلقائي للغة ويندوز** | **نعم** (Win32 API) | غير مستقر |
| **استهلاك المعالج** | **~0.0%** (Native Event Loop) | استهلاك عالٍ للذاكرة |

---

## 🚀 البدء السريع في 30 ثانية

1. **حمّل** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **انقر مرتين** للتشغيل. يعمل البرنامج في شريط المهام (أيقونة **`F`** الزرقاء) ويكتشف لغتك تلقائياً.
3. **ابدأ الكتابة** في أي تطبيق (كروم، تيليجرام، وورد، VS Code) واستخدم الاختصارات أدناه.

---

## ⌨️ الاختصارات الافتراضية

| الاختصار | الوضع | الوظيفة | تبديل لغة ويندوز تلقائياً؟ |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **إصلاح التخطيط (ذكي)** | يصلح النص المحدد (أو كامل الحقل إن لم تحدد شيئاً) | ✅ **نعم** |
| `Ctrl + Alt + Q` | **إصلاح التخطيط (التحديد)** | يصلح النص المحدد *فقط* | ❌ **لا** |
| `Alt + W` | **التحويل الصوتي (ذكي)** | يحول الفرانكو إلى عربية (أونلاين + أوفلاين) | ✅ **نعم** |
| `Ctrl + Alt + W` | **التحويل الصوتي (التحديد)** | يحول النص المحدد *فقط* | ❌ **لا** |

> 💡 **نصيحة:** انقر بالزر الأيمن على أيقونة البرنامج ← **Open `config.json`** لتخصيص الاختصارات ثم **Reload config**.

---

## 🌍 دليل الـ 11 لغة المدمجة

يدعم FixLang **11 لغة مدمجة** مباشرة. بدّل بينها في أي وقت عبر **Tray Icon ← Active Language**.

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
<summary><b>📖 اضغط لعرض أمثلة الاستخدام خطوة بخطوة</b></summary>

1. **إصلاح جملة كاملة (`Alt + Q`):** كتبت `sghl` بالخطأ؟ اضغط `Alt + Q` ➔ تتحول إلى `سلام` وتتبدل اللغة للعربية.
2. **إصلاح كلمة واحدة (`Ctrl + Alt + Q`):** حدد الكلمة الخاطئة فقط واضغط `Ctrl + Alt + Q`.
3. **الكتابة الصوتية (`Alt + W`):** اكتب `marhaba` واضغط `Alt + W` ➔ `مرحبا`.

</details>

---

## ⚙️ شريط المهام والتخصيص

انقر بالزر الأيمن على أيقونة **FixLang (`F`)** للتحكم الكامل:

* **Active Language:** التبديل الفوري بين الـ 11 لغة.
* **Auto-Switch Windows Language:** تفعيل/تعطيل التبديل التلقائي للغة ويندوز.
* **Online Transliteration (Google):** التبديل بين الوضع الهجين والأوفلاين 100%.
* **Run at Windows Startup:** التشغيل التلقائي مع ويندوز (`HKCU`).
* **Suspend Hotkeys:** إيقاف الاختصارات مؤقتاً (مثالي للألعاب).
* **Open / Reload `config.json`:** تخصيص الإعدادات وتطبيقها فوراً.

---

## 🛠️ البناء من المصدر

تحتاج فقط إلى [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```

</div>

---

<div align="center" dir="rtl">

### ⭐ إذا أنقذك FixLang من إعادة الكتابة ولو مرة واحدة، امنحه نجمة (Star)!

يستغرق الأمر ثانية واحدة ويساعد المستخدمين الآخرين.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>