<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 زبان‌ها:** [🇬🇧 English](../README.md) · **🇮🇷 فارسی** · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### هوشمند، فوق‌سریع و بی‌نقص. حل دائمی مشکل تایپ اشتباه کیبورد فقط با یک کلید.

**ابزار هوشمند، خلاقانه و فوق‌سریع ویندوز (نوشته‌شده با Rust) برای حل مشکل عوض نکردن کیبورد انگلیسی در تایپ فارسی و تبدیل آنی فینگلیش به فارسی در ۱۱ زبان بدون نیاز به نصب.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**دانلود FixLang-Windows-x64.exe (آماده اجرا — بدون نیاز به نصب)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*هوشمندی بدون نیاز به تنظیمات • سرعت آنی و بومی • مدیریت بی‌نقص کلیپ‌بورد و زبان ویندوز*

</div>

---

<div dir="rtl">

## 🔍 مشکلات رایجی که FixLang در لحظه حل می‌کند

اگر تا حالا هر کدام از این عبارت‌ها را در گوگل جستجو کرده‌ای، **FixLang** دقیقاً برای حل دائمی همین دردسر ساخته شده است:

* **حل مشکل عوض نکردن کیبورد انگلیسی در تایپ فارسی:** وقتی یک جمله کامل نوشته‌ای و تازه می‌بینی به‌جای «سلام خوبی؟» روی صفحه نوشته شده sghl o,fd? — بدون پاک کردن و دوباره تایپ کردن، فقط با Alt + Q اصلاحش کن.
* **تبدیل حروف انگلیسی تایپ‌شده به اشتباه به فارسی (و برعکس) در ویندوز ۱۰ و ۱۱:** کارکرد آنی در تلگرام، کروم، ورد (Word)، نوت‌پد، اکسل، دیسکورد و VS Code.
* **فراموش کردن تغییر زبان کیبورد در ویندوز و تعویض خودکار آن:** بعد از اصلاح متن، زبان کیبورد ویندوز هم به‌صورت خودکار روی فارسی (یا انگلیسی) قرار می‌گیرد تا بی‌وقفه به تایپ ادامه دهی.
* **تبدیل فینگلیش به فارسی با یک کلید (آنلاین و آفلاین):** بنویس salam chetori و با Alt + W فوری به «سلام چطوری» تبدیل کن؛ حتی وقتی اینترنت نداری موتور آفلاین داخلی در کسری از ثانیه کار را انجام می‌دهد.
* **بهترین نرم‌افزار هوشمند اصلاح تایپ فارسی و انگلیسی:** بدون تبلیغات، بدون کند کردن سیستم، با پشتیبانی کامل از نیم‌فاصله (ZWNJ)، Shift و CapsLock.

---

## 🧠 نحوه عملکرد کامل FixLang (پشت پرده چطور کار می‌کند؟)

طراحی FixLang بر پایه **هوشمندی، سرعت آنی و دقت بی‌نقص** است. هر بار که کلید میانبر را فشار می‌دهی، یک چرخه ۵ مرحله‌ای در کمتر از ۰.۱ ثانیه اجرا می‌شود:

* **۱. تشخیص خودکار و هوشمند زبان (خواندن KLID ویندوز):** در اولین اجرا، FixLang به‌صورت خودکار زبان‌های نصب‌شده روی ویندوزت را می‌خواند و زبان فعال (مثلاً فارسی) را بدون نیاز به هیچ تنظیم دستی تشخیص می‌دهد.
* **۲. دریافت هوشمند متن با حفظ کامل کلیپ‌بورد:** در حالت هوشمند (Alt + Q / Alt + W)، اگر بخشی از متن را انتخاب کرده باشی همان بخش و اگر چیزی انتخاب نکرده باشی کل متن کادر فعلی را هوشمندانه می‌خواند؛ در حالی که اطلاعات قبلی کلیپ‌بوردت را حفظ می‌کند.
* **۳. موتور دوقلوی اصلاح چیدمان و فینگلیش:** کلید Alt + Q با یک موتور دوطرفه دقیق (با شناخت کامل Shift، CapsLock و نیم‌فاصله فارسی) حروف اشتباه را به معادل واقعی کیبورد تبدیل می‌کند. کلید Alt + W نیز متن فینگلیش را به **موتور ترکیبی هوشمند** می‌فرستد (تبدیل دقیق با Google Input Tools با حداکثر مهلت ۱.۵ ثانیه + موتور آفلاین فوری در صورت نبود اینترنت).
* **۴. محافظت هوشمند از توکن‌ها (Token Protection):** ساختارهای حساس مثل لینک‌ها (URL)، ایمیل‌ها و عبارت‌های خاص در جمله‌های ترکیبی به‌صورت هوشمند مدیریت می‌شوند تا متن خراب نشود.
* **۵. جایگزینی آنی و تغییر خودکار زبان ویندوز (Win32 API):** متن اصلاح‌شده در همان لحظه جایگزین می‌شود و در حالت هوشمند، برنامه مستقیماً از طریق Win32 API زبان کیبورد ویندوز را عوض می‌کند تا کلمه بعدی را درست تایپ کنی.

---

## ✨ چرا FixLang یک سر و گردن بالاتر است؟

| قابلیت | ⚡ FixLang (Rust) | ابزارهای معمولی |
| :--- | :---: | :--- |
| **هوشمندی و سرعت واکنش** | **آنی و بومی با Rust** (کمتر از ۰.۱ ثانیه) | کند و دارای تأخیر |
| **تشخیص خودکار زبان** | **بله** (خواندن KLID ویندوز بدون تنظیمات) | نیاز به تنظیم دستی |
| **تبدیل فینگلیش ترکیبی** | **آنلاین (گوگل) + آفلاین فوری** | معمولاً ندارد یا فقط آنلاین |
| **تغییر خودکار زبان ویندوز** | **دقیق و پایدار (Win32 API)** | ناپایدار یا بدون پشتیبانی |
| **پرتابل و بدون نیاز به نصب** | **تک‌فایل ~۱.۶ مگابایت** (بدون نصاب) | نصاب‌های سنگین ۴۰ تا ۱۵۰ مگابایت |
| **مصرف منابع پس‌زمینه** | **~۰.۰٪ CPU** (Native Event Loop) | مصرف بالای رم و پردازنده |

---

## 🚀 شروع سریع در ۳۰ ثانیه

1. فایل [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) را **دانلود** کن.
2. روی آن **دوبار کلیک** کن. برنامه بی‌صدا کنار ساعت ویندوز (آیکون آبی **`F`**) اجرا شده و زبان ویندوزت را خودکار تشخیص می‌دهد.
3. در هر برنامه‌ای (تلگرام، کروم، ورد، VS Code، نوت‌پد) تایپ کن و هر وقت زبان کیبوردت اشتباه بود از میانبرهای زیر استفاده کن.

---

## ⌨️ کلیدهای میانبر پیش‌فرض

| میانبر | حالت | کارکرد | تغییر خودکار زبان ویندوز؟ |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **اصلاح چیدمان (هوشمند)** | اصلاح متن انتخاب‌شده (یا کل کادر اگر متنی انتخاب نباشد) | ✅ **بله** |
| `Ctrl + Alt + Q` | **اصلاح چیدمان (انتخابی)** | اصلاح *فقط* متن انتخاب‌شده بدون دست زدن به زبان فعلی | ❌ **خیر** (حفظ زبان فعلی) |
| `Alt + W` | **تبدیل فینگلیش (هوشمند)** | تبدیل فینگلیش به فارسی (گوگل با تایم‌اوت ۱.۵ ثانیه + آفلاین فوری) | ✅ **بله** |
| `Ctrl + Alt + W` | **تبدیل فینگلیش (انتخابی)** | تبدیل *فقط* متن فینگلیش انتخاب‌شده | ❌ **خیر** |

> 💡 **نکته حرفه‌ای:** می‌خواهی میانبرها را عوض کنی؟ روی آیکون کنار ساعت راست‌کلیک کن ← **Open `config.json`** ← کلید دلخواهت را تنظیم کن ← **Reload config**.

---

## 🌍 راهنمای کامل ۱۱ زبان پشتیبانی‌شده

FixLang به‌صورت داخلی از **۱۱ زبان** پشتیبانی می‌کند. هر زمان خواستی از منوی **Tray Icon ← Active Language** بین زبان‌ها جابه‌جا شو.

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
<summary><b>📖 برای مشاهده مثال‌های گام‌به‌گام کلیک کن</b></summary>

1. **اصلاح کل جمله اشتباه (`Alt + Q`):** به اشتباه تایپ کردی `sghl o,fd?`؟ بدون اینکه متن را انتخاب کنی `Alt + Q` بزن ➔ فوری تبدیل می‌شود به `سلام خوبی؟` و زبان کیبورد ویندوزت هم فارسی می‌شود.
2. **اصلاح یک کلمه وسط متن انگلیسی (`Ctrl + Alt + Q`):** نوشتی `Hello sghl world`؟ فقط `sghl` را انتخاب کن و `Ctrl + Alt + Q` بزن ➔ `Hello سلام world` در حالی که کیبوردت انگلیسی می‌ماند.
3. **تایپ فینگلیش به فارسی (`Alt + W`):** بنویس `salam chetori` و `Alt + W` بزن ➔ تبدیل فوری به `سلام چطوری` با گوگل یا موتور آفلاین داخلی.

</details>

---

## ⚙️ منوی System Tray و شخصی‌سازی کامل

روی آیکون **FixLang (`F`)** کنار ساعت ویندوز راست‌کلیک کن تا همه امکانات را آنی کنترل کنی:

* **Active Language:** جابه‌جایی آنی بین ۱۱ زبان داخلی.
* **Auto-Switch Windows Language:** روشن/خاموش کردن تغییر خودکار زبان ویندوز.
* **Online Transliteration (Google):** انتخاب بین حالت ترکیبی (آنلاین + آفلاین) یا ۱۰۰٪ آفلاین.
* **Run at Windows Startup:** اجرای خودکار همراه با روشن شدن ویندوز (`HKCU`).
* **Suspend Hotkeys:** غیرفعال کردن موقت میانبرها (عالی برای بازی‌ها و نرم‌افزارهای تمام‌صفحه).
* **Open / Reload `config.json`:** شخصی‌سازی میانبرها در `AppData\Roaming\FixLang\config.json` و اعمال زنده بدون بستن برنامه.

---

## 🛠️ بیلد از سورس کد

می‌خواهی کد را بررسی کنی یا خودت کامپایل کنی؟ فقط به [Rust](https://www.rust-lang.org/tools/install) نیاز داری:

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```

</div>

---

<div align="center" dir="rtl">

### ⭐ اگر FixLang حتی یک بار از دوباره تایپ کردن نجاتت داد، یک ستاره (Star) به پروژه بده!

فقط ۱ ثانیه وقت می‌گیرد و باعث می‌شود بقیه کاربران فارسی‌زبان و دوزبانه هم این ابزار را پیدا کنند.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>