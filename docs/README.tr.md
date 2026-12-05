<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Diller:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · **🇹🇷 Türkçe** · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Silip Yeniden Yazmayı Bırakın. Klavye Düzenini Tek Tuşla Düzeltin.

**Rust ile yazılmış, süper hızlı ve taşınabilir Windows aracı: 11 dilde yanlış klavye düzenini anında düzeltir ve fonetik dönüştürme sunar.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**FixLang-Windows-x64.exe İndir (Taşınabilir — Kurulum Gerektirmez)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Sistem Tepsisinde sessiz çalışır • ~0% CPU • %100 Açık Kaynak*

</div>

---



## 😤 Her İki Dilli Kullanıcının Bildiği Sorun

Tüm mesajı yazıp ekrana baktığınızda yanlış dil yüzünden `sghl` veya `ghbdtn` yazdığınızı görürsünüz.

Silip tekrar yazmak odağınızı bozar, ağır uygulamalar ise 150 MB RAM tüketir.

**FixLang bunu 0.1 saniyede çözer:**
1. **`Alt + Q`** basın — metin anında düzelir **ve** Windows klavye dili otomatik değişir.
2. **`Alt + W`** basın — fonetik yazın (`sh` ➔ `ş`) ve hibrit (**Google + Çevrimdışı**) olarak dönüştürün.

---

## ✨ Neden FixLang?

| Özellik | ⚡ FixLang (Rust) | Diğer Araçlar |
| :--- | :---: | :--- |
| **Dosya Boyutu** | **~1.6 MB** (Tek `.exe`) | 40 MB – 150 MB+ |
| **Kurulum** | **Yok** (%100 Taşınabilir) | Ağır Kurulum |
| **Otomatik Algılama** | **Evet** (Windows KLIDs) | Manuel Ayar |
| **Hibrit Fonetik** | **Çevrimiçi + Çevrimdışı** | Genellikle Yok |
| **Otomatik Dil Değiştirme** | **Evet** (Win32 API) | Kararsız |
| **Arka Plan CPU** | **~0.0%** (Native Event Loop) | Yüksek RAM |

---

## 🚀 30 Saniyede Hızlı Başlangıç

1. [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest) dosyasını **indirin**.
2. **Çift tıklayın** — saat yanındaki mavi **`F`** ikonu dilinizi otomatik algılar.
3. Her yerde **yazmaya başlayın** ve kısayolları kullanın.

---

## ⌨️ Varsayılan Kısayollar

| Kısayol | Mod | İşlev | Otomatik Dil Değiştir? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Düzen Düzeltme (Akıllı)** | Seçili metni veya tüm alanı düzeltir | ✅ **Evet** |
| `Ctrl + Alt + Q` | **Düzen Düzeltme (Seçim)** | *Sadece* seçili metni düzeltir | ❌ **Hayır** |
| `Alt + W` | **Fonetik (Akıllı)** | Fonetik metni dönüştürür (Çevrimiçi + Çevrimdışı) | ✅ **Evet** |
| `Ctrl + Alt + W` | **Fonetik (Seçim)** | *Sadece* seçili metni dönüştürür | ❌ **Hayır** |

> 💡 **İpucu:** İkona sağ tıklayın → **Open `config.json`** → değiştirin → **Reload config**.

---

## 🌍 11 Dahili Dil Rehberi

FixLang **11 dahili dil** içerir. **Tray Icon → Active Language** ile anında değiştirin.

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
<summary><b>📖 Adım adım kullanım örnekleri için tıklayın</b></summary>

1. **Tüm Cümle (`Alt + Q`):** Yanlış düzeni tek tuşla düzeltir ve dili değiştirir.
2. **Tek Kelime (`Ctrl + Alt + Q`):** Sadece seçili kelimeyi düzeltir.
3. **Fonetik (`Alt + W`):** `sh` ➔ `ş`, `ch` ➔ `ç` anında dönüşüm.

</details>

---

## ⚙️ Sistem Tepsisi ve Özelleştirme

**FixLang (`F`)** ikonuna sağ tıklayın:

* **Active Language:** 11 dil arasında anında geçiş.
* **Auto-Switch Windows Language:** Otomatik dil değiştirmeyi aç/kapat.
* **Online Transliteration (Google):** Hibrit veya %100 Çevrimdışı mod.
* **Run at Windows Startup:** Windows başlangıcında çalıştır.
* **Suspend Hotkeys:** Kısayolları geçici durdur (oyunlar için ideal).
* **Open / Reload `config.json`:** Canlı ayar güncelleme.

---

## 🛠️ Kaynaktan Derleme

Sadece [Rust](https://www.rust-lang.org/tools/install) gereklidir:

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ FixLang zaman kazandırdıysa bir Star vermeyi unutmayın!

1 saniye sürer ve diğer kullanıcıların projeyi keşfetmesine yardımcı olur.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>