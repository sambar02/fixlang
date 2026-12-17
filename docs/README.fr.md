<div align="center">

<img src="../assets/banner.jpg" alt="FixLang Banner" width="100%" />

**🌍 Langues:** [🇬🇧 English](../README.md) · [🇮🇷 فارسی](README.fa.md) · [🇸🇦 العربية](README.ar.md) · [🇷🇺 Русский](README.ru.md) · [🇮🇱 עברית](README.he.md) · [🇬🇷 Ελληνικά](README.el.md) · [🇮🇳 हिन्दी](README.hi.md) · **🇫🇷 Français** · [🇩🇪 Deutsch](README.de.md) · [🇹🇷 Türkçe](README.tr.md) · [🇺🇦 Українська](README.uk.md) · [🇮🇶 کوردی](README.ckb.md)

# ⚡ FixLang

### Intelligent. Ultra-rapide. Impeccable. Corrigez votre clavier en une touche.

**Un utilitaire Windows intelligent et instantané écrit en Rust pour corriger les erreurs AZERTY ↔ QWERTY, basculer la langue du système et convertir le texte phonétique sur 11 langues.**

[![GitHub Release](https://img.shields.io/github/v/release/sambar02/fixlang?style=for-the-badge&color=2563EB&label=Download)](https://github.com/sambar02/fixlang/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/sambar02/fixlang/total?style=for-the-badge&color=10B981)](https://github.com/sambar02/fixlang/releases)
[![Speed](https://img.shields.io/badge/Speed-Instant%20Native-F59E0B?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Languages](https://img.shields.io/badge/Languages-11%20Built--in-8B5CF6?style=for-the-badge)](https://github.com/sambar02/fixlang/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows)](https://github.com/sambar02/fixlang/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

### 👇 [**Télécharger FixLang-Windows-x64.exe (Prêt à l'emploi — Sans installation)**](https://github.com/sambar02/fixlang/releases/latest) 👇

*Zéro configuration • Vitesse native instantanée • Gestion propre du presse-papiers*

</div>

---



## 🔍 Les problèmes résolus par FixLang

Si vous avez déjà cherché sur Google une solution à l'un de ces soucis, **FixLang** est fait pour vous :

* **Corriger un texte tapé en QWERTY au lieu d'AZERTY sans tout retaper (qzerty ➔ zerty) :** une simple pression sur Alt + Q corrige toute la phrase.
* **Clavier passé en anglais sur Windows 10 / 11 :** convertissez instantanément le texte déjà saisi dans Chrome, Word, Teams, Discord ou VS Code.
* **Oublié de changer la langue du clavier avant d'écrire :** FixLang corrige le texte ET rebascule automatiquement votre disposition Windows via Win32 API.
* **Outil rapide pour utilisateurs bilingues (AZERTY / QWERTY / arabe / russe / persan) :** basculez entre 11 langues intégrées depuis la barre des tâches.
* **Conversion phonétique hybride (en ligne + hors ligne) :** transformez instantanément une saisie latine en écriture native avec Alt + W.

---

## 🧠 Comment fonctionne FixLang ?

À chaque raccourci clavier, un pipeline natif en 5 étapes s'exécute en moins de 0,1 seconde :

* **1. Détection automatique des claviers Windows (KLIDs) :** au lancement, FixLang lit les dispositions installées sur Windows et sélectionne automatiquement votre langue.
* **2. Capture intelligente & préservation du presse-papiers :** en mode Smart (Alt + Q / Alt + W), il capture la sélection ou tout le champ actif tout en préservant votre presse-papiers.
* **3. Double moteur intelligent :** Alt + Q applique un mappage physique bidirectionnel gérant Shift, CapsLock et les caractères spéciaux (AZERTY ↔ QWERTY). Alt + W utilise un **moteur hybride** (Google Input Tools 1.5s + moteur hors ligne instantané).
* **4. Protection des jetons (Token Protection) :** les liens (URLs) et adresses e-mail restent intacts dans les phrases bilingues.
* **5. Remplacement instantané & bascule Win32 API :** le texte corrigé remplace l'erreur sur place et Windows bascule automatiquement sur la bonne langue.

---

## ✨ Pourquoi choisir FixLang ?

| Fonctionnalité | ⚡ FixLang (Rust) | Outils classiques |
| :--- | :---: | :--- |
| **Intelligence & Vitesse** | **Rust natif instantané** (<0,1 s) | Lents / Latence |
| **Détection automatique** | **Oui** (Windows KLIDs) | Configuration manuelle |
| **Translittération hybride** | **En ligne (Google) + Hors ligne** | Souvent absente |
| **Bascule auto Windows** | **Win32 API fiable** | Instable |
| **Portabilité** | **Un seul .exe ~1.6 Mo** (Sans installation) | Installateur 40–150 Mo |
| **Ressources en arrière-plan** | **~0.0% CPU** (Native Event Loop) | Forte consommation RAM |

---

## 🚀 Démarrage rapide en 30 secondes

1. **Téléchargez** [`FixLang-Windows-x64.exe`](https://github.com/sambar02/fixlang/releases/latest).
2. **Double-cliquez** — l'icône bleue **`F`** apparaît près de l'horloge et détecte votre langue.
3. **Tapez** partout et utilisez les raccourcis ci-dessous.

---

## ⌨️ Raccourcis par défaut

| Raccourci | Mode | Action | Bascule auto Windows ? |
| :--- | :--- | :--- | :---: |
| `Alt + Q` | **Correction (Intelligent)** | Corrige la sélection ou tout le champ | ✅ **Oui** |
| `Ctrl + Alt + Q` | **Correction (Sélection)** | Corrige *uniquement* le texte sélectionné | ❌ **Non** |
| `Alt + W` | **Translittération (Intelligent)** | Convertit le texte phonétique (Google + Hors ligne) | ✅ **Oui** |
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

1. **Phrase complète (`Alt + Q`) :** `qzerty` ➔ `azerty` avec bascule automatique de Windows.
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

Cela prend 1 seconde et aide d'autres utilisateurs à découvrir le projet.

[![Star History](https://img.shields.io/github/stars/sambar02/fixlang?style=social)](https://github.com/sambar02/fixlang)

</div>