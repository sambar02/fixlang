<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Langues:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · **🇫🇷 Français** · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Arrêtez d'effacer et de retaper. Corrigez la disposition du clavier en une touche.

**Utilitaire Windows ultra-rapide et portable en Rust qui corrige instantanément les erreurs de clavier (AZERTY ↔ QWERTY) et la translittération sur 11 langues.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Size](https://img.shields.io/badge/Size-~1.6%20MB-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Télécharger FixLang-Windows-x64.exe (Portable — Sans Installation)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Discret dans la barre des tâches • ~0% CPU • 100% Open Source*

</div>

---



## 😤 Le problème de tout utilisateur bilingue

Vous tapez tout un message et voyez `qzerty` ou `sghl` parce que le clavier était dans la mauvaise langue.

Tout effacer casse votre rythme, et les logiciels lourds consomment 150 Mo de RAM.

**FixLang règle cela en 0,1 seconde :**
1. Appuyez sur **`Alt + Q`** — le texte est corrigé **et** la langue Windows bascule automatiquement.
2. Appuyez sur **`Alt + W`** — convertissez le texte phonétique en mode hybride (**Google + Hors ligne**).

---

## ✨ Pourquoi FixLang ?

| Fonctionnalité | ⚡ FixLang (Rust) | Outils classiques |
| :--- | :---: | :--- |
| **Taille** | **~1.6 Mo** (Un seul `.exe`) | 40 Mo – 150 Mo+ |
| **Installation** | **Non** (100% Portable) | Installateur lourd |
| **Détection auto** | **Oui** (Windows KLIDs) | Configuration manuelle |
| **Translittération hybride** | **En ligne + Hors ligne** | Souvent absente |
| **Bascule auto Windows** | **Oui** (Win32 API) | Instable |
| **CPU en arrière-plan** | **~0.0%** (Native Event Loop) | Forte RAM |

---

## 🚀 Démarrage rapide en 30 secondes

1. **Téléchargez** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Double-cliquez** — l'icône bleue **`F`** apparaît près de l'horloge.
3. **Tapez** partout et utilisez les raccourcis ci-dessous.

---

## ⌨️ Raccourcis par défaut

| Raccourci | Mode | Action | Bascule auto Windows ? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Correction (Intelligent)** | Corrige la sélection ou tout le champ | ✅ **Oui** |
| `Ctrl + Alt + Q` | **Correction (Sélection)** | Corrige *uniquement* le texte sélectionné | ❌ **Non** |
| `Alt + W` | **Translittération (Intelligent)** | Convertit le texte phonétique (En ligne + Hors ligne) | ✅ **Oui** |
| `Ctrl + Alt + W` | **Translittération (Sélection)** | Convertit *uniquement* la sélection | ❌ **Non** |

> 💡 **Astuce :** Clic droit sur l'icône → **Open `config.json`** → modifiez → **Reload config**.

---

## 🌍 Guide des 11 langues intégrées

FixLang intègre **11 langues**. Changez à tout moment via **Tray Icon → Active Language**.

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
<summary><b>📖 Cliquez pour voir des exemples d'utilisation</b></summary>

1. **Phrase complète (`Alt + Q`) :** `qzerty` ➔ `azerty` avec bascule automatique.
2. **Un seul mot (`Ctrl + Alt + Q`) :** Sélectionnez le mot et appuyez sur `Ctrl + Alt + Q`.
3. **Phonétique (`Alt + W`) :** Conversion instantanée en ligne + hors ligne.

</details>

---

## ⚙️ Barre système & Personnalisation

Clic droit sur **FixLang (`F`)** :

* **Active Language :** Basculez entre les 11 langues.
* **Auto-Switch Windows Language :** Active/désactive la bascule auto.
* **Online Transliteration (Google) :** Hybride ou 100% Hors ligne.
* **Run at Windows Startup :** Lancement au démarrage de Windows.
* **Suspend Hotkeys :** Pause temporaire (idéal pour les jeux).
* **Open / Reload `config.json` :** Personnalisation en direct.

---

## 🛠️ Compiler depuis les sources

Vous avez seulement besoin de [Rust](https://www.rust-lang.org/tools/install) :

```bash
git clone https://github.com/sambar02/fixlang.git
cd fixlang
cargo test
cargo build --release
```



---

<div align="center">

### ⭐ Si FixLang vous a fait gagner du temps, mettez une Star !

Cela prend 1 seconde et aide d'autres utilisateurs.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>