<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 भाषाएँ:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · **🇮🇳 हिन्दी** · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### स्मार्ट, बेहद तेज़ और सटीक। एक ही कुंजी से गलत कीबोर्ड लेआउट सुधारें।

**Rust में बना बुद्धिमान और अल्ट्रा-फास्ट Windows टूल जो 11 भाषाओं में गलत टाइप हुए कीबोर्ड लेआउट को तुरंत सुधारता है और Hinglish को हिन्दी (देवनागरी) में बदलता है।**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**FixLang-Windows-x64.exe डाउनलोड करें (तुरंत चलाएँ — बिना इंस्टॉलेशन)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*शून्य-सेटअप स्मार्ट पहचान • तुरंत नेटिव स्पीड • क्लिपबोर्ड और भाषा का सटीक नियंत्रण*

</div>

---



## 🔍 रोज़मर्रा की समस्याएँ जिन्हें FixLang तुरंत हल करता है

अगर आपने कभी Google पर इनमें से कोई समस्या खोजी है, तो **FixLang** खास आपके लिए बनाया गया है:

* **गलत कीबोर्ड भाषा में टाइप किया गया टेक्स्ट बिना मिटाए कैसे सुधारें:** पूरा संदेश टाइप करने के बाद गलत अक्षर दिखें तो Alt + Q दबाते ही टेक्स्ट तुरंत ठीक हो जाता है।
* **Windows 10 / 11 में इंग्लिश कीबोर्ड से हिन्दी टाइपिंग की समस्या का समाधान:** Chrome, WhatsApp Web, Telegram, MS Word और VS Code में हर जगह काम करता है।
* **Hinglish से हिन्दी (
amaste ➔ नमस्ते) बदलने का सबसे तेज़ तरीका:** Alt + W दबाएँ और Google Input Tools + तुरंत ऑफलाइन इंजन से देवनागरी में लिखें।
* **Google Input Tools Windows के लिए तेज़ ऑनलाइन + ऑफलाइन विकल्प:** इंटरनेट न होने पर भी ऑफलाइन इंजन बिना रुके काम करता है।
* **टेक्स्ट सुधारने के बाद Windows कीबोर्ड भाषा अपने आप बदलना:** Win32 API की मदद से सिस्टम भाषा तुरंत बदल जाती है ताकि अगली लाइन सही भाषा में टाइप हो।

---

## 🧠 FixLang अंदर से कैसे काम करता है?

हर बार जब आप शॉर्टकट दबाते हैं, तो Rust का 5-चरणीय स्मार्ट इंजन 0.1 सेकंड से कम समय में काम पूरा करता है:

* **1. ऑटोमैटिक भाषा पहचान (Windows KLIDs):** शुरू होते ही FixLang आपके Windows में इंस्टॉल कीबोर्ड भाषाओं को पढ़ता है और बिना मैन्युअल सेटअप के सही भाषा चुन लेता है।
* **2. स्मार्ट टेक्स्ट कैप्चर और क्लिपबोर्ड सुरक्षा:** स्मार्ट मोड (Alt + Q / Alt + W) में यह चयनित टेक्स्ट या पूरे इनपुट फ़ील्ड को पढ़ता है और आपके पुराने क्लिपबोर्ड डेटा को सुरक्षित रखता है।
* **3. डबल स्मार्ट इंजन:** Alt + Q दोनों दिशाओं में कीबोर्ड लेआउट (InScript QWERTY ↔ देवनागरी) को Shift/CapsLock के साथ सटीकता से बदलता है। Alt + W हाइब्रिड फोनेटिक इंजन चलाता है (1.5 सेकंड टाइमआउट के साथ Google ऑनलाइन + तुरंत ऑफलाइन बैकअप)।
* **4. स्मार्ट टोकन सुरक्षा (Token Protection):** मिश्रित वाक्यों में URL और ईमेल जैसे तकनीकी हिस्से सुरक्षित रहते हैं।
* **5. तुरंत रिप्लेसमेंट और Win32 ऑटो भाषा स्विच:** सुधरा हुआ टेक्स्ट तुरंत जगह ले लेता है और Windows की भाषा अपने आप स्विच हो जाती है।

---

## ✨ FixLang क्यों चुनें?

| विशेषता | ⚡ FixLang (Rust) | अन्य टूल |
| :--- | :---: | :--- |
| **स्मार्टनेस और गति** | **नेटिव Rust स्पीड** (<0.1 सेकंड) | धीमे और लैगी |
| **ऑटो भाषा पहचान** | **हाँ** (Windows KLIDs) | मैन्युअल सेटअप |
| **हाइब्रिड लिप्यंतरण** | **Online (Google) + Offline** | आमतौर पर अनुपलब्ध |
| **ऑटो Windows भाषा स्विच** | **स्थिर Win32 API** | अस्थिर |
| **पोर्टेबिलिटी** | **सिंगल ~1.6 MB .exe** (बिना इंस्टॉलेशन) | भारी इंस्टॉलर 40–150 MB |
| **बैकग्राउंड संसाधन** | **~0.0% CPU** (Native Event Loop) | अधिक RAM उपयोग |

---

## 🚀 30-सेकंड क्विक स्टार्ट

1. [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) **डाउनलोड** करें।
2. **डबल-क्लिक** करें — यह System Tray (नीला **`F`** आइकन) में चलेगा और आपकी भाषा पहचान लेगा।
3. कहीं भी **टाइप करें** और नीचे दिए गए शॉर्टकट का उपयोग करें।

---

## ⌨️ डिफ़ॉल्ट शॉर्टकट

| शॉर्टकट | मोड | कार्य | ऑटो भाषा बदलें? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **लेआउट सुधार (स्मार्ट)** | चयनित या पूरा टेक्स्ट सुधारता है | ✅ **हाँ** |
| `Ctrl + Alt + Q` | **लेआउट सुधार (चयन)** | *केवल* चयनित टेक्स्ट सुधारता है | ❌ **नहीं** |
| `Alt + W` | **लिप्यंतरण (स्मार्ट)** | 
amaste ➔ नमस्ते (Google + Offline) | ✅ **हाँ** |
| `Ctrl + Alt + W` | **लिप्यंतरण (चयन)** | *केवल* चयनित टेक्स्ट बदलता है | ❌ **नहीं** |

> 💡 **टिप:** ट्रे आइकन पर राइट-क्लिक करें → **Open `config.json`** → शॉर्टकट बदलें → **Reload config**।

---

## 🌍 11 अंतर्निहित भाषाएँ

FixLang में **11 भाषाएँ** शामिल हैं। **Tray Icon → Active Language** से कभी भी बदलें।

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
<summary><b>📖 उपयोग के उदाहरण देखने के लिए क्लिक करें</b></summary>

1. **पूरा वाक्य (`Alt + Q`):** गलत लेआउट को एक क्लिक में सुधारें और भाषा ऑटो-स्विच करें।
2. **एक शब्द (`Ctrl + Alt + Q`):** केवल चयनित शब्द को सुधारें।
3. **फोनेटिक (`Alt + W`):** `namaste` लिखें और `Alt + W` दबाएँ ➔ `नमस्ते`।

</details>

---

## ⚙️ सिस्टम ट्रे और कस्टमाइज़ेशन

**FixLang (`F`)** आइकन पर राइट-क्लिक करें:

* **Active Language:** 11 भाषाओं के बीच तुरंत स्विच करें।
* **Auto-Switch Windows Language:** ऑटो भाषा स्विच चालू/बंद करें।
* **Online Transliteration (Google):** हाइब्रिड या 100% ऑफलाइन मोड।
* **Run at Windows Startup:** Windows स्टार्टअप के साथ चलाएँ।
* **Suspend Hotkeys:** शॉर्टकट अस्थायी रूप से रोकें (गेमिंग के लिए बढ़िया)।
* **Open / Reload `config.json`:** लाइव सेटिंग्स बदलें।

---

## 🛠️ सोर्स से बिल्ड करें

आपको केवल [Rust](https://www.rust-lang.org/tools/install) चाहिए:

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ यदि FixLang ने आपका समय बचाया, तो कृपया एक Star दें!

इसमें 1 सेकंड लगता है और अन्य उपयोगकर्ताओं की मदद होती है।

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>