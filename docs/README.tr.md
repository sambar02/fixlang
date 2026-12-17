<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Diller:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇫🇷 Français](README.fr.md) · [🇩🇪 Deutsch](README.de.md) · **🇹🇷 Türkçe** · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Akıllı. Işık Hızında. Kusursuz. Klavye Düzenini Tek Tuşla Düzeltin.

**Rust ile geliştirilmiş akıllı ve anlık Windows aracı: yanlış klavye düzeninde yazılan metinleri tek tuşla düzeltir, sistem dilini otomatik değiştirir ve 11 dilde hibrit fonetik dönüştürme sunar.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**FixLang-Windows-x64.exe İndir (Kurulumsuz — Anında Çalışır)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Ayar Gerektirmeyen Zeka • Anlık Yerel Hız • Kusursuz Pano ve Dil Yönetimi*

</div>

---



## 🔍 FixLang'in Anında Çözdüğü Sorunlar

Google'da bu sorunlardan herhangi birini arattıysanız, **FixLang** tam olarak bu derdi kalıcı çözmek için tasarlandı:

* **İngilizce klavyede yanlış yazılan Türkçe metni silmeden düzeltme (i[,.; ➔ ığöçş):** metni silip baştan yazmak yerine tek bir Alt + Q ile anında düzeltin.
* **Klavye dilini değiştirmeyi unuttum (Windows 10 / 11):** Chrome, Word, Telegram, WhatsApp Web, Discord ve VS Code dahil tüm uygulamalarda çalışır.
* **Türkçe karakter olmadan yazılan metni otomatik dönüştürme (sh ➔ ş, ch ➔ ç):** Alt + W ile çevrimiçi (Google) + çevrimdışı hibrit fonetik motoru kullanın.
* **Türkçe Q ↔ İngilizce QWERTY ve İ/ı sorununu tek tuşla çözme:** büyük/küçük harf ve Türkçe özel karakterleri hatasız eşler.
* **Düzeltme sonrası Windows klavye dilini otomatik değiştirme:** Win32 API ile klavye diliniz otomatik geçer, yazmaya kesintisiz devam edersiniz.

---

## 🧠 FixLang Arka Planda Nasıl Çalışır?

Kısayola her bastığınızda Rust tabanlı 5 aşamalı akıllı motor 0.1 saniyeden kısa sürede işlemi tamamlar:

* **1. Ayarsız Otomatik Dil Algılama (Windows KLIDs):** Açılışta Windows'ta yüklü klavye düzenlerini okur ve aktif dilinizi otomatik seçer.
* **2. Akıllı Metin Yakalama ve Pano Koruması:** Akıllı modda (Alt + Q / Alt + W) seçili metni veya tüm giriş alanını okurken mevcut pano verilerinizi korur.
* **3. Çift Akıllı Dönüştürme Motoru:** Alt + Q iki yönlü fiziksel tuş eşlemesi yapar (Shift, CapsLock ve İ/ı desteğiyle). Alt + W ise **Hibrit Fonetik Motor** kullanır (1.5 sn zaman aşımıyla Google + anlık çevrimdışı motor).
* **4. Akıllı Token Koruması (Token Protection):** Karışık cümlelerdeki URL'ler ve e-posta adresleri bozulmadan korunur.
* **5. Anlık Değiştirme ve Win32 Otomatik Dil Geçişi:** Düzeltilen metin anında yerine yazılır ve Windows klavye dili otomatik olarak güncellenir.

---

## ✨ Neden FixLang?

| Özellik | ⚡ FixLang (Rust) | Diğer Araçlar |
| :--- | :---: | :--- |
| **Zeka ve Hız** | **Anlık Yerel Rust** (<0.1 sn) | Yavaş / Gecikmeli |
| **Otomatik Algılama** | **Evet** (Windows KLIDs) | Manuel Ayar |
| **Hibrit Fonetik** | **Çevrimiçi (Google) + Çevrimdışı** | Genellikle Yok |
| **Otomatik Dil Değiştirme** | **Kararlı Win32 API** | Kararsız |
| **Taşınabilirlik** | **Tek .exe ~1.6 MB** (Kurulumsuz) | 40–150 MB+ Kurulum |
| **Arka Plan Kaynak Kullanımı** | **~0.0% CPU** (Native Event Loop) | Yüksek RAM |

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
| `Alt + W` | **Fonetik (Akıllı)** | Fonetik metni dönüştürür (Google + Çevrimdışı) | ✅ **Evet** |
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

1. **Tüm Cümle (`Alt + Q`):** Yanlış düzeni tek tuşla düzeltir ve Windows dilini otomatik değiştirir.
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