<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Мови:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · **🇺🇦 Українська** · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Розумний. Блискавичний. Бездоганний. Виправлення розкладки одним натисканням.

**Інтелектуальна утиліта для Windows на Rust: миттєво виправляє текст у неправильній розкладці, автоматично перемикає мову Windows та конвертує трансліт на 11 мовах.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Завантажити FixLang-Windows-x64.exe (Готовий до роботи — без встановлення)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Робота без налаштування • Миттєва нативна швидкість • Бережна робота з буфером обміну*

</div>

---



## 🔍 Проблеми, які FixLang вирішує миттєво

Якщо ви хоч раз шукали в Google рішення цих проблем, **FixLang** створено саме для вас:

* **Як виправити текст, набраний англійською розкладкою замість української (ghbdsn ➔ привіт):** без стирання і передруковування — достатньо натиснути Alt + Q.
* **Забув перемкнути мову клавіатури в Windows 10 / 11:** працює в Telegram, Chrome, Word, Discord, VS Code та будь-яких інших програмах.
* **Найкраща швидка альтернатива Punto Switcher для української мови:** повна підтримка літер ї, є, ґ, і без гальмувань і нав'язливих автозамін.
* **Перетворення трансліту на українську (pryvit ➔ привіт) однією клавішею:** гібридний рушій (Google Input Tools + миттєвий офлайн-режим).
* **Автоматичне перемикання мови клавіатури Windows після виправлення:** система одразу переходить на потрібну мову через Win32 API.

---

## 🧠 Як працює FixLang зсередини

Кожне натискання гарячої клавіші запускає точний 5-етапний конвеєр на Rust, що виконується за частки секунди:

* **1. Автовизначення мови без налаштування (Windows KLIDs):** під час запуску програма зчитує встановлені розкладки Windows та сама обирає активну мову.
* **2. Розумне захоплення тексту і захист буфера обміну:** у розумному режимі (Alt + Q / Alt + W) бере виділення або все поле вводу, зберігаючи ваш буфер обміну.
* **3. Подвійний інтелектуальний рушій:** Alt + Q виконує двостороннє зіставлення клавіш із підтримкою Shift, CapsLock та ї, є, ґ. Alt + W конвертує трансліт через **гібридний рушій** (Google 1.5с + миттєвий офлайн).
* **4. Захист токенів (Token Protection):** посилання (URL) та email-адреси не псуються у змішаних реченнях.
* **5. Миттєва заміна та автоперемикання через Win32 API:** виправлений текст підставляється миттєво, а мова Windows змінюється автоматично.

---

## ✨ Чому FixLang?

| Функція | ⚡ FixLang (Rust) | Звичайні утиліти |
| :--- | :---: | :--- |
| **Швидкість і точність** | **Нативний Rust** (<0.1 сек) | Затримки |
| **Автовизначення** | **Так** (Windows KLIDs) | Ручне налаштування |
| **Гібридний трансліт** | **Онлайн (Google) + Офлайн** | Зазвичай відсутній |
| **Автозміна мови Windows** | **Надійний Win32 API** | Нестабільно |
| **Портативність** | **Один .exe ~1.6 МБ** (Без встановлення) | Інсталятор 40–150 МБ+ |
| **Навантаження в фоні** | **~0.0% CPU** (Native Event Loop) | Високе споживання RAM |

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

1. **Уся фраза (`Alt + Q`):** Набрали `ghbdsn`? Натисніть `Alt + Q` ➔ `привіт` + автозміна мови.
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

Це займе 1 секунду і допоможе іншим користувачам знайти проєкт.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>