<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Языки:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · **🇷🇺 Русский** · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Хватит стирать и перепечатывать. Исправляйте раскладку одним нажатием.

**Молниеносная портативная утилита для Windows на Rust: мгновенно исправляет ошибочную раскладку и конвертирует транслит на 11 языках без настройки.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Скачать FixLang-Windows-x64.exe (Portable — без установки)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Работает тихо в трее • ~0% нагрузки на CPU • 100% Open Source*

</div>

---



## 😤 Проблема, знакомая каждому

Вы набираете целое сообщение и видите `ghbdtn`, `sghl` или `akuo`, потому что забыли переключить раскладку.

Удалять и печатать заново сбивает с мысли, а тяжёлые программы съедают по 150 МБ ОЗУ.

**FixLang решает это за 0.1 секунды:**
1. Нажмите **`Alt + Q`** — текст мгновенно исправится, **а** раскладка Windows переключится автоматически.
2. Нажмите **`Alt + W`** — печатайте транслитом (`privet`) и конвертируйте в кириллицу через **Google + мгновенный офлайн**.

---

## ✨ Почему FixLang?

| Функция | ⚡ FixLang (Rust) | Обычные переключатели |
| :--- | :---: | :--- |
| **Размер файла** | **~1.6 МБ** (один `.exe`) | 40 МБ – 150 МБ+ |
| **Установка** | **Нет** (100% Portable) | Тяжёлый установщик |
| **Автоопределение языка** | **Да** (Windows KLIDs) | Ручная настройка |
| **Гибридный транслит** | **Онлайн + Офлайн** | Обычно нет |
| **Автопереключение Windows** | **Да** (Win32 API) | Нестабильно |
| **Нагрузка на CPU** | **~0.0%** (Native Event Loop) | Высокое потребление RAM |

---

## 🚀 Быстрый старт за 30 секунд

1. **Скачайте** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Запустите** двойным кликом — значок **`F`** появится в трее и сам определит язык Windows.
3. **Печатайте** где угодно (Chrome, Telegram, VS Code, Word) и используйте горячие клавиши.

---

## ⌨️ Горячие клавиши по умолчанию

| Клавиши | Режим | Действие | Автосмена языка Windows? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Раскладка (Умный)** | Исправляет выделение (или всё поле, если ничего не выделено) | ✅ **Да** |
| `Ctrl + Alt + Q` | **Раскладка (Выделение)** | Исправляет *только* выделенный текст | ❌ **Нет** |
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

1. **Вся фраза (`Alt + Q`):** Набрали `ghbdtn`? Нажмите `Alt + Q` ➔ `привет` + автосмена языка.
2. **Одно слово (`Ctrl + Alt + Q`):** Выделите только ошибочное слово и нажмите `Ctrl + Alt + Q`.
3. **Транслит (`Alt + W`):** Наберите `privet kak dela` и нажмите `Alt + W` ➔ `привет как дела`.

</details>

---

## ⚙️ Системный трей и настройка

Нажмите ПКМ на значок **FixLang (`F`)** в трее:

* **Active Language:** мгновенный выбор любого из 11 языков.
* **Auto-Switch Windows Language:** вкл/выкл автопереключения раскладки.
* **Online Transliteration (Google):** гибридный режим или 100% офлайн.
* **Run at Windows Startup:** автозапуск Windows (`HKCU`).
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

Это займёт 1 секунду и поможет другим найти проект.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>