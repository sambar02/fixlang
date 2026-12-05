<div align="center" dir="rtl">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 زبان‌ها:** [🇬🇧 English](../README.md) · **🇮🇷 فارسی** · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### دیگر پاک نکن و دوباره ننویس! اصلاح چیدمان کیبورد فقط با یک کلید.

**ابزار هوشمند، فوق‌سریع و پرتابل ویندوز (نوشته‌شده با Rust) برای اصلاح آنی تایپ اشتباه و تبدیل فینگلیش به فارسی در ۱۱ زبان بدون نیاز به نصب.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**دانلود FixLang-Windows-x64.exe (پرتابل — بدون نیاز به نصب)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*اجرای بی‌صدا در کنار ساعت ویندوز • مصرف CPU نزدیک به صفر • ۱۰۰٪ متن‌باز*

</div>

---

<div dir="rtl">

## 😤 مشکلی که هر کاربر دوزبانه می‌شناسد

یک پیام کامل تایپ می‌کنی، سرت را بالا می‌آوری و می‌بینی به جای فارسی نوشته‌ای `sghl` یا `ghbdtn` چون کیبورد روی زبان اشتباه بوده است.

پاک کردن و دوباره نوشتن تمرکزت را به هم می‌زند و برنامه‌های سنگین ۱۵۰ مگابایت رم اشغال می‌کنند.

**FixLang این مشکل را در ۰.۱ ثانیه حل می‌کند:**
1. **`Alt + Q`** را بزن — متن فوراً اصلاح می‌شود **و** زبان کیبورد ویندوز هم خودکار عوض می‌شود تا بی‌وقفه ادامه بدهی.
2. **`Alt + W`** را بزن — فینگلیش بنویس (مثل `salam chetori`) تا با موتور ترکیبی **آنلاین (گوگل) + آفلاین فوری** به فارسی تبدیل شود.

---

## ✨ چرا FixLang؟

| ویژگی | ⚡ FixLang (Rust) | ابزارهای معمولی |
| :--- | :---: | :--- |
| **حجم فایل اجرایی** | **~۱.۶ مگابایت** (تک‌فایل `.exe`) | ۴۰ تا ۱۵۰+ مگابایت |
| **نیاز به نصب** | **خیر** (۱۰۰٪ پرتابل) | نصاب سنگین |
| **تشخیص خودکار زبان** | **بله** (خواندن KLID ویندوز) | تنظیم دستی |
| **تبدیل فینگلیش ترکیبی** | **آنلاین + آفلاین فوری** | معمولاً ندارد یا فقط آنلاین |
| **تغییر خودکار زبان ویندوز** | **بله** (Win32 API) | ناپایدار |
| **مصرف CPU پس‌زمینه** | **~۰.۰٪** (Native Event Loop) | مصرف رم و CPU بالا |

---

## 🚀 شروع سریع در ۳۰ ثانیه

1. فایل [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) را **دانلود** کن.
2. روی آن **دوبار کلیک** کن. برنامه کنار ساعت ویندوز (آیکون آبی **`F`**) اجرا شده و زبان ویندوزت را خودکار تشخیص می‌دهد.
3. در هر برنامه‌ای (کروم، تلگرام، VS Code، ورد، نوت‌پد) تایپ کن و از میانبرهای زیر استفاده کن.

---

## ⌨️ کلیدهای میانبر پیش‌فرض

| میانبر | حالت | کارکرد | تغییر خودکار زبان ویندوز؟ |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **اصلاح چیدمان (هوشمند)** | اصلاح متن انتخاب‌شده (یا کل کادر اگر متنی انتخاب نباشد) | ✅ **بله** |
| `Ctrl + Alt + Q` | **اصلاح چیدمان (انتخابی)** | اصلاح *فقط* متن انتخاب‌شده | ❌ **خیر** (حفظ زبان فعلی) |
| `Alt + W` | **تبدیل فینگلیش (هوشمند)** | تبدیل فینگلیش به فارسی (آنلاین با تایم‌اوت ۱.۵ ثانیه + آفلاین) | ✅ **بله** |
| `Ctrl + Alt + W` | **تبدیل فینگلیش (انتخابی)** | تبدیل *فقط* متن فینگلیش انتخاب‌شده | ❌ **خیر** |

> 💡 **نکته حرفه‌ای:** میانبرها را دوست نداری؟ روی آیکون کنار ساعت راست‌کلیک کن ← **Open `config.json`** ← کلیدها را تغییر بده ← **Reload config**.

---

## 🌍 راهنمای کامل ۱۱ زبان

FixLang به‌صورت پیش‌فرض از **۱۱ زبان داخلی** پشتیبانی می‌کند. هر زمان خواستی از منوی **Tray Icon ← Active Language** زبان را عوض کن.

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

1. **اصلاح کل جمله (`Alt + Q`):** به اشتباه `sghl o,fd?` تایپ کردی؟ بدون انتخاب متن `Alt + Q` بزن ➔ تبدیل به `سلام خوبی؟` و تغییر خودکار کیبورد به فارسی.
2. **اصلاح یک کلمه (`Ctrl + Alt + Q`):** وسط جمله انگلیسی فقط کلمه اشتباه را انتخاب کن و `Ctrl + Alt + Q` بزن تا زبان کیبوردت انگلیسی بماند.
3. **تایپ فینگلیش (`Alt + W`):** بنویس `salam chetori` و `Alt + W` بزن ➔ تبدیل فوری با گوگل یا موتور آفلاین داخلی.

</details>

---

## ⚙️ منوی System Tray و شخصی‌سازی

روی آیکون **FixLang (`F`)** کنار ساعت ویندوز راست‌کلیک کن تا همه چیز را بدون ترمینال کنترل کنی:

* **Active Language:** جابه‌جایی آنی بین ۱۱ زبان داخلی.
* **Auto-Switch Windows Language:** روشن/خاموش کردن تغییر خودکار زبان ویندوز.
* **Online Transliteration (Google):** انتخاب بین حالت ترکیبی (آنلاین + آفلاین) یا ۱۰۰٪ آفلاین.
* **Run at Windows Startup:** اجرای خودکار همراه با روشن شدن ویندوز (`HKCU`).
* **Suspend Hotkeys:** غیرفعال کردن موقت میانبرها (عالی برای بازی‌ها).
* **Open / Reload `config.json`:** شخصی‌سازی میانبرها در `AppData\Roaming\FixLang\config.json` و اعمال آنی.

---

## 🛠️ بیلد از سورس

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

فقط ۱ ثانیه وقت می‌گیرد و به بقیه کاربران دوزبانه کمک می‌کند پروژه را پیدا کنند.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>