<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 اللغات:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · **🇸🇦 العربية** · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### ذكي، فائق السرعة، ومتقن. أصلح أخطاء لغة لوحة المفاتيح بضغطة زر واحدة.

**أداة ويندوز ذكية وإبداعية مكتوبة بلغة Rust لحل مشكلة الكتابة بالإنجليزي بدل العربي وتحويل الفرانكو (Arabizi) إلى عربي عبر 11 لغة فورياً وبدون تثبيت.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**تحميل FixLang-Windows-x64.exe (جاهز للتشغيل — بدون تثبيت)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*ذكاء بدون إعدادات • سرعة فورية أصلية • تعامل متقن مع الحافظة ولغة النظام*

</div>

---

<div dir="rtl">

## 🔍 مشاكل يومية يحلها FixLang في لحظة

إذا سبق وبحثت في جوجل عن أي من هذه المشاكل أثناء الكتابة على ويندوز، فقد صُمّم **FixLang** خصيصاً لك:

* **حل مشكلة الكتابة بالإنجليزي بدل العربي بدون مسح النص:** تكتب جملة كاملة لتكتشف أنك كتبت sghl أو hgsghl ugd;l بدل السلام عليكم — اضغط Alt + Q لإصلاحها فوراً.
* **نسيت تحويل لغة الكيبورد في ويندوز 10 و 11:** تحويل الكلام الإنجليزي المكتوب بالخطأ إلى عربي (والعكس) داخل كروم، تيليجرام، وورد، وواتساب ويب.
* **تحويل الفرانكو (Arabizi) إلى عربي بضغطة زر أونلاين وأوفلاين:** اكتب marhaba أو salam واضغط Alt + W للتحويل الفوري عبر محرك هجين (جوجل + أوفلاين).
* **تبديل لغة الكيبورد تلقائياً في ويندوز بعد التصحيح:** لا مزيد من تكرار الخطأ؛ الأداة تبدّل لغة ويندوز تلقائياً عبر Win32 API لتكمل الكتابة بسلاسة.
* **برنامج سريع وذكي لتصحيح أخطاء تخطيط لوحة المفاتيح:** يعمل بصمت دون إبطاء الجهاز مع دعم كامل لحرف لا وعلامات الترقيم.

---

## 🧠 كيف يعمل FixLang من الداخل؟

صُمّم FixLang ليعمل بذكاء وسرعة فائقة دون تشتيت انتباهك. عند الضغط على الاختصار، تتم 5 خطوات دقيقة خلال أجزاء من الثانية:

* **1. اكتشاف تلقائي للغات ويندوز (Windows KLIDs):** فور التشغيل، يقرأ البرنامج اللغات المثبتة على جهازك ويختار لغتك النشطة تلقائياً بدون إعداد يدوي.
* **2. التقاط ذكي للنص مع حماية الحافظة (Clipboard):** في الوضع الذكي (Alt + Q / Alt + W) يلتقط النص المحدد أو كامل الحقل إن لم تحدد شيئاً، مع الحفاظ على محتوى الحافظة.
* **3. محرك تحويل مزدوج ذكي:** الاختصار Alt + Q يستخدم خريطة مفاتيح ثنائية الاتجاه تدعم Shift و CapsLock والوصلات مثل لا. والاختصار Alt + W يحول الكتابة الصوتية (الفرانكو) عبر **محرك هجين** (Google Input Tools بمهلة 1.5 ثانية + محرك أوفلاين فوري عند انقطاع الإنترنت).
* **4. حماية الرموز الذكية (Token Protection):** يحافظ على الروابط (URLs) وعناوين البريد الإلكتروني سليمة داخل الجمل المختلطة.
* **5. استبدال فوري وتبديل تلقائي للغة النظام (Win32 API):** يستبدل النص المصحّح في مكانه ويبدّل لغة لوحة مفاتيح ويندوز تلقائياً لتتابع الكتابة فوراً.

---

## ✨ لماذا FixLang؟

| الميزة | ⚡ FixLang (Rust) | الأدوات التقليدية |
| :--- | :---: | :--- |
| **الذكاء وسرعة الاستجابة** | **سرعة أصلية بـ Rust** (<0.1 ثانية) | بطيئة ومتقطعة |
| **اكتشاف تلقائي للغة** | **نعم** (قراءة Windows KLIDs) | إعداد يدوي |
| **تحويل الفرانكو الهجين** | **أونلاين (Google) + أوفلاين فوري** | غير موجود أو أونلاين فقط |
| **تبديل تلقائي للغة ويندوز** | **دقيق ومستقر (Win32 API)** | غير مستقر |
| **سهولة الحمل والحجم** | **ملف واحد ~1.6 MB** (بدون تثبيت) | مثبّت ضخم 40–150 MB |
| **استهلاك موارد الخلفية** | **~0.0% CPU** (Native Event Loop) | استهلاك مرتفع للذاكرة |

---

## 🚀 البدء السريع في 30 ثانية

1. **حمّل** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **انقر مرتين** للتشغيل — يعمل البرنامج بصمت في شريط المهام (أيقونة **`F`** الزرقاء) ويكتشف لغتك تلقائياً.
3. **ابدأ الكتابة** في أي تطبيق (كروم، تيليجرام، وورد، VS Code) واستخدم الاختصارات أدناه.

---

## ⌨️ الاختصارات الافتراضية

| الاختصار | الوضع | الوظيفة | تبديل لغة ويندوز تلقائياً؟ |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **إصلاح التخطيط (ذكي)** | يصلح النص المحدد (أو كامل الحقل إن لم تحدد شيئاً) | ✅ **نعم** |
| `Ctrl + Alt + Q` | **إصلاح التخطيط (التحديد)** | يصلح النص المحدد *فقط* دون تغيير لغة النظام | ❌ **لا** |
| `Alt + W` | **التحويل الصوتي (ذكي)** | يحول الفرانكو إلى عربي (Google + أوفلاين فوري) | ✅ **نعم** |
| `Ctrl + Alt + W` | **التحويل الصوتي (التحديد)** | يحول النص المحدد *فقط* | ❌ **لا** |

> 💡 **نصيحة:** انقر بالزر الأيمن على الأيقونة ← **Open `config.json`** لتخصيص الاختصارات ثم **Reload config**.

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

1. **إصلاح جملة كاملة (`Alt + Q`):** كتبت `sghl` بالخطأ؟ اضغط `Alt + Q` ➔ تتحول إلى `سلام` وتتبدل اللغة للعربية تلقائياً.
2. **إصلاح كلمة واحدة (`Ctrl + Alt + Q`):** حدد الكلمة الخاطئة فقط واضغط `Ctrl + Alt + Q` مع إبقاء اللغة الحالية كما هي.
3. **الكتابة بالفرانكو (`Alt + W`):** اكتب `marhaba` واضغط `Alt + W` ➔ `مرحبا`.

</details>

---

## ⚙️ شريط المهام والتخصيص

انقر بالزر الأيمن على أيقونة **FixLang (`F`)** للتحكم الفوري:

* **Active Language:** التبديل الفوري بين الـ 11 لغة.
* **Auto-Switch Windows Language:** تفعيل/تعطيل التبديل التلقائي للغة ويندوز.
* **Online Transliteration (Google):** التبديل بين الوضع الهجين والأوفلاين 100%.
* **Run at Windows Startup:** التشغيل التلقائي مع ويندوز (`HKCU`).
* **Suspend Hotkeys:** إيقاف الاختصارات مؤقتاً (مثالي للألعاب).
* **Open / Reload `config.json`:** تخصيص الاختصارات وتطبيقها مباشرة.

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

يستغرق الأمر ثانية واحدة ويساعد المستخدمين الآخرين على اكتشاف المشروع.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>