<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Языки:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · **🇷🇺 Русский** · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Умный. Молниеносный. Безупречный. Исправление раскладки в одно нажатие.

**Интеллектуальная утилита для Windows на Rust: мгновенно исправляет текст, набранный в неправильной раскладке, переключает язык системы и конвертирует транслит на 11 языках.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Скачать FixLang-Windows-x64.exe (Готов к работе — без установки)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Работа без настройки • Мгновенная нативная скорость • Бережная работа с буфером обмена*

</div>

---



## 🔍 Какие проблемы решает FixLang

Если вы когда-либо искали в Google решение этих проблем, **FixLang** создан именно для вас:

* **Как исправить текст, набранный в неправильной раскладке клавиатуры (ghbdtn ➔ привет):** мгновенный перевод английских букв в русские без удаления и перепечатывания.
* **Забыл переключить раскладку на Windows 10 / 11:** работает в любом приложении — Telegram, Chrome, Word, Discord, VS Code и Блокноте.
* **Лучшая быстрая альтернатива Punto Switcher для Windows:** без навязчивых автозамен, без тормозов и без лишнего мусора — полный контроль по горячим клавишам.
* **Перевод транслита в кириллицу (privet ➔ привет) одной кнопкой:** гибридный движок (Google Input Tools + мгновенный офлайн-режим).
* **Автоматическое переключение языка Windows после исправления:** раскладка сразу меняется на нужную через Win32 API, чтобы вы продолжили печатать без ошибок.

---

## 🧠 Как устроен и работает FixLang

Каждое нажатие горячей клавиши запускает продуманный 5-этапный конвейер на Rust, который выполняется за доли секунды:

* **1. Автоопределение языка без настройки (Windows KLIDs):** при запуске утилита считывает установленные раскладки Windows и сама выбирает рабочую языковую пару.
* **2. Умный захват текста и сохранение буфера обмена:** в умном режиме (Alt + Q / Alt + W) программа берёт выделенный фрагмент или всё поле ввода целиком, аккуратно сохраняя ваш буфер обмена.
* **3. Двойной интеллектуальный движок:** Alt + Q выполняет двунаправленное сопоставление клавиш с учётом Shift, CapsLock и спецсимволов. Alt + W переводит транслит через **гибридный движок** (онлайн-запрос Google с таймаутом 1.5с + мгновенный встроенный офлайн-алгоритм с поддержкой shch, zh, yo).
* **4. Защита технических токенов (Token Protection):** ссылки (URL), email-адреса и специальные конструкции не ломаются при конвертации смешанного текста.
* **5. Мгновенная замена и автопереключение через Win32 API:** исправленный текст подставляется на место ошибочного, а язык Windows переключается автоматически.

---

## ✨ Почему выбирают FixLang?

| Возможность | ⚡ FixLang (Rust) | Обычные переключатели |
| :--- | :---: | :--- |
| **Скорость и точность** | **Нативный Rust** (<0.1 сек) | Задержки и лаги |
| **Автоопределение языка** | **Да** (Windows KLIDs) | Ручная настройка |
| **Гибридный транслит** | **Онлайн (Google) + Офлайн** | Обычно отсутствует |
| **Автосмена языка Windows** | **Надёжный Win32 API** | Нестабильно |
| **Портативность** | **Один файл ~1.6 МБ** (Без установки) | Установщик 40–150 МБ+ |
| **Нагрузка в фоне** | **~0.0% CPU** (Native Event Loop) | Высокое потребление RAM |

---

## 🚀 Быстрый старт за 30 секунд

1. **Скачайте** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Запустите** двойным кликом — синий значок **`F`** появится в трее и сам определит язык Windows.
3. **Печатайте** где угодно и используйте горячие клавиши ниже.

---

## ⌨️ Горячие клавиши по умолчанию

| Клавиши | Режим | Действие | Автосмена языка Windows? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Раскладка (Умный)** | Исправляет выделение (или всё поле, если ничего не выделено) | ✅ **Да** |
| `Ctrl + Alt + Q` | **Раскладка (Выделение)** | Исправляет *только* выделенный текст | ❌ **Нет** (язык остаётся) |
| `Alt + W` | **Транслит (Умный)** | Конвертирует транслит (Google 1.5с + офлайн) | ✅ **Да** |
| `Ctrl + Alt + W` | **Транслит (Выделение)** | Конвертирует *только* выделенный транслит | ❌ **Нет** |

> 💡 **Совет:** ПКМ по значку в трее → **Open `config.json`** → измените клавиши → **Reload config**.

---

## 🌍 Все 11 встроенных языков

В FixLang встроено **11 языков**. Переключайтесь в любой момент через **Tray Icon → Active Language**.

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
<summary><b>📖 Нажмите, чтобы увидеть примеры использования</b></summary>

1. **Вся фраза (`Alt + Q`):** Набрали `ghbdtn rfr ltkf?`? Нажмите `Alt + Q` ➔ `привет как дела?` + автопереключение раскладки.
2. **Одно слово (`Ctrl + Alt + Q`):** Выделите только `ghbdtn` внутри английской фразы и нажмите `Ctrl + Alt + Q`.
3. **Транслит (`Alt + W`):** Наберите `privet kak dela` и нажмите `Alt + W` ➔ `привет как дела`.

</details>

---

## ⚙️ Системный трей и настройка

Нажмите ПКМ на значок **FixLang (`F`)** в трее:

* **Active Language:** мгновенный выбор любого из 11 языков.
* **Auto-Switch Windows Language:** вкл/выкл автопереключения раскладки.
* **Online Transliteration (Google):** гибридный режим или 100% офлайн.
* **Run at Windows Startup:** автозапуск с Windows (`HKCU`).
* **Suspend Hotkeys:** временная пауза (удобно в играх).
* **Open / Reload `config.json`:** настройка клавиш на лету.

---

## 🛠️ Сборка из исходников

Нужен только [Rust](https://www.rust-lang.org/tools/install):

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ Если FixLang сэкономил вам время — поставьте Star!

Это займёт 1 секунду и поможет другим пользователям найти проект.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>