<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Мови:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · **🇺🇦 Українська** · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Досить стирати й передруковувати. Виправляйте розкладку одним натисканням.

**Миттєва портативна утиліта для Windows на Rust: виправляє розкладку та конвертує трансліт на 11 мовах без налаштування.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Завантажити FixLang-Windows-x64.exe (Portable — без встановлення)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Працює тихо в треї • ~0% CPU • 100% Open Source*

</div>

---



## 😤 Проблема, знайома кожному

Ви набираєте повідомлення і бачите `ghbdsn` замість `привіт`, бо клавіатура була на іншій мові.

Стирати й друкувати наново збиває з думки, а важкі програми займають 150 МБ RAM.

**FixLang вирішує це за 0.1 секунди:**
1. Натисніть **`Alt + Q`** — текст миттєво виправиться, **а** мова Windows перемкнеться автоматично.
2. Натисніть **`Alt + W`** — друкуйте транслітом (`pryvit`) і конвертуйте через **Google + офлайн**.

---

## ✨ Чому FixLang?

| Функція | ⚡ FixLang (Rust) | Звичайні утиліти |
| :--- | :---: | :--- |
| **Розмір файлу** | **~1.6 МБ** (один `.exe`) | 40 МБ – 150 МБ+ |
| **Встановлення** | **Ні** (100% Portable) | Важкий інсталятор |
| **Автовизначення** | **Так** (Windows KLIDs) | Ручне налаштування |
| **Гібридний трансліт** | **Онлайн + Офлайн** | Зазвичай відсутній |
| **Автозміна мови Windows** | **Так** (Win32 API) | Нестабільно |
| **Навантаження CPU** | **~0.0%** (Native Event Loop) | Високе споживання RAM |

---

## 🚀 Швидкий старт за 30 секунд

1. **Завантажте** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Запустіть** — синя іконка **`F`** у треї автоматично визначить мову Windows.
3. **Друкуйте** будь-де та користуйтеся гарячими клавішами.

---

## ⌨️ Гарячі клавіші за замовчуванням

| Клавіші | Режим | Дія | Автозміна мови Windows? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Розкладка (Розумний)** | Виправляє виділення або все поле | ✅ **Так** |
| `Ctrl + Alt + Q` | **Розкладка (Виділення)** | Виправляє *лише* виділений текст | ❌ **Ні** |
| `Alt + W` | **Трансліт (Розумний)** | Конвертує трансліт (Google + офлайн) | ✅ **Так** |
| `Ctrl + Alt + W` | **Трансліт (Виділення)** | Конвертує *лише* виділений текст | ❌ **Ні** |

> 💡 **Порада:** ПКМ по іконці → **Open `config.json`** → змініть клавіші → **Reload config**.

---

## 🌍 Усі 11 вбудованих мов

FixLang підтримує **11 мов**. Перемикайтеся через **Tray Icon → Active Language**.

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
<summary><b>📖 Натисніть для прикладів використання</b></summary>

1. **Уся фраза (`Alt + Q`):** Набрали `ghbdsn`? Натисніть `Alt + Q` ➔ `привіт`.
2. **Одне слово (`Ctrl + Alt + Q`):** Виділіть слово та натисніть `Ctrl + Alt + Q`.
3. **Трансліт (`Alt + W`):** Наберіть `pryvit` і натисніть `Alt + W` ➔ `привіт`.

</details>

---

## ⚙️ Системний трей та налаштування

ПКМ по іконці **FixLang (`F`)**:

* **Active Language:** миттєвий вибір із 11 мов.
* **Auto-Switch Windows Language:** увімк./вимк. автозміну мови.
* **Online Transliteration (Google):** гібридний або 100% офлайн режим.
* **Run at Windows Startup:** автозапуск Windows.
* **Suspend Hotkeys:** тимчасова пауза (зручно в іграх).
* **Open / Reload `config.json`:** налаштування на льоту.

---

## 🛠️ Збірка з вихідного коду

Потрібен лише [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ Якщо FixLang заощадив ваш час — поставте Star!

Це займе 1 секунду і допоможе іншим користувачам.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>