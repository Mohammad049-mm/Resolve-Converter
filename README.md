# Resolve Converter
![Resolv Converter Vorschau](screenshot.png)

Ein schlankes, natives Desktop-Tool für Linux (geschrieben in **Rust** mit `egui`), das deinen Video-Workflow für **DaVinci Resolve Free** unter Linux mithilfe von **Nvidia-GPUs (NVDEC/NVENC)** beschleunigt.

Da die kostenlose Version von DaVinci Resolve unter Linux kein H.264/H.265 oder AAC-Audio unterstützt, übernimmt dieses Tool automatisch sowohl die Vorbereitung der Rohdaten als auch die anschließende GPU-Kompression des fertigen Exports.

---

## ✨ Funktionen

* **1. Für DaVinci Resolve vorbereiten:** Wandelt H.264/H.265-Videos per CUDA-Hardware-Dekodierung in DaVinci-kompatibles **DNxHR SQ** (`.mov`) mit unkomprimiertem **PCM-Audio** um.
* **2. Fertige Videos komprimieren:** Komprimiert den großen Resolve-Export blitzschnell über die Nvidia-GPU (**AV1** oder **H.265 / HEVC** via NVENC) wieder auf eine kompakte Größe herunter.
* **Stapelverarbeitung (Batch):** Beliebig viele Videos gleichzeitig per Datei-Dialog oder **Drag & Drop** verarbeiten.
* **Qualitäts-Presets:** Einfache Auswahl über eine Dropdown-Liste (*Ultra CQ 18*, *Optimal CQ 23*, *Kompakt CQ 28*, *Klein CQ 33*).
* **Live-Fortschrittsbalken:** Exakte Prozentanzeige in Echtzeit über alle ausgewählten Dateien hinweg in einer fixierten Statusleiste am unteren Fensterrand.
* **Freie Zielordner-Wahl:** Optionaler Ausgabeordner wählbar (Standard: Quellordner).

---

## 📋 Systemvoraussetzungen

Damit die Hardware-Beschleunigung genutzt werden kann, müssen auf dem Linux-System folgende Komponenten eingerichtet sein:

1. **Nvidia-Grafikkarte** mit proprietären Treibern und CUDA-Support (`nvidia-smi` muss verfügbar sein).
2. **FFmpeg & FFprobe** mit aktiviertem Nvidia-Support (`nvenc`, `nvdec`, `cuda`).

### Fedora (via RPM Fusion)
```bash
sudo dnf install akmod-nvidia xorg-x11-drv-nvidia-cuda
sudo dnf swap ffmpeg-free ffmpeg --allowerasing
```

### Ubuntu / Debian / Linux Mint
```bash
sudo apt update && sudo apt install ffmpeg
```
*(Zudem muss der proprietäre Nvidia-Treiber installiert sein).*

---

## 🚀 Installation

Lade das passende Paket aus den [GitHub Releases](../../releases) herunter:

### Option 1: Fedora-Installer (`.rpm` – Empfohlen für Fedora)
Einfach die `.rpm`-Datei im Dateimanager doppelklicken (installiert über GNOME Software inklusive Startmenü-Icon) oder im Terminal installieren:

```bash
sudo dnf install ./resolve-converter-*.x86_64.rpm
```

### Option 2: AppImage (Alle Linux-Distributionen)
Keine Installation nötig – ausführbar machen und starten:

```bash
chmod +x Resolve_Converter-x86_64.AppImage
./Resolve_Converter-x86_64.AppImage
```
*(Tipp: Für die Menü- und Dock-Integration unter GNOME/Wayland empfiehlt sich das kostenlose Tool **Gear Lever**).*

---

## 🛠️ Selbst kompilieren & Pakete bauen

Repository klonen und im Projektordner ausführen:

```bash
git clone https://github.com
cd resolve-converter
cargo run --release
```

### Eigenes `.rpm`-Paket bauen (Fedora)
```bash
cargo install cargo-generate-rpm
cargo build --release
cargo generate-rpm
# Ergebnis liegt unter: target/generate-rpm/resolve-converter-*.x86_64.rpm
```

### Eigenes AppImage bauen
```bash
./build-appimage.sh
```

---

## 🧰 Tech-Stack

* **Sprache:** Rust
* **GUI:** `eframe` / `egui`
* **Datei-Dialoge:** `rfd`
* **Video-Engine:** `FFmpeg` / `FFprobe` (Nvidia NVENC / CUDA)
