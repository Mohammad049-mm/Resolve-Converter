# Resolve Converter

Ein schlankes, natives Desktop-Tool für Linux (geschrieben in **Rust** mit `egui`), das deinen Video-Workflow für **DaVinci Resolve Free** unter Linux mithilfe von **Nvidia-GPUs (NVDEC/NVENC)** beschleunigt.

Da die kostenlose Version von DaVinci Resolve unter Linux kein H.264/H.265 oder AAC-Audio unterstützt, übernimmt dieses Tool automatisch sowohl die Vorbereitung der Rohdaten als auch die anschließende GPU-Kompression des fertigen Exports.

---

## ✨ Funktionen

* **1. Für DaVinci Resolve vorbereiten:** Wandelt H.264/H.265-Videos per CUDA-Hardware-Dekodierung in DaVinci-kompatibles **DNxHR SQ** (`.mov`) mit unkomprimiertem **PCM-Audio** um.
* **2. Fertige Videos komprimieren:** Komprimiert den großen Resolve-Export blitzschnell über die Nvidia-GPU (**AV1** oder **H.265 / HEVC** via NVENC) wieder auf eine kompakte Größe herunter.
* **Stapelverarbeitung (Batch):** Beliebig viele Videos gleichzeitig per Datei-Dialog oder **Drag & Drop** verarbeiten.
* **Qualitäts-Presets:** Einfache Auswahl über eine Dropdown-Liste (*Ultra CQ 18*, *Optimal CQ 23*, *Kompakt CQ 28*, *Klein CQ 33*).
* **Live-Fortschrittsbalken:** Exakte Prozentanzeige in Echtzeit über alle ausgewählten Dateien hinweg.
* **Freie Zielordner-Wahl:** Optionaler Ausgabeordner wählbar (Standard: Quellordner).

---

## 📦 Was ist im AppImage enthalten?

* **Enthalten:** Die komplette Anwendung inklusive aller benötigten GUI- und Systembibliotheken (keine Rust-, Cargo- oder GTK-Installation nötig).
* **Vom System des Nutzers benötigt:** Ein installierter **Nvidia-Treiber** sowie **FFmpeg & FFprobe** mit NVENC-Support (diese müssen direkt vom Betriebssystem kommen, damit die Grafikkarte sauber angesprochen wird).

---

## 📋 Systemvoraussetzungen einrichten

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

## 🚀 Nutzung (AppImage)

Lade einfach das fertige **AppImage** aus den [Releases](../../releases) herunter und mache es ausführbar:

```bash
chmod +x Resolve_Converter-x86_64.AppImage
./Resolve_Converter-x86_64.AppImage
```

*(Alternativ im Dateimanager unter Eigenschaften -> Berechtigungen „Als Programm ausführen“ aktivieren und doppelklicken).*

---

## 🛠️ Selbst kompilieren

Falls du das Projekt selbst aus dem Quellcode bauen möchtest:

```bash
git clone https://github.com
cd resolve-converter
cargo run --release
```

---

## 🧰 Tech-Stack

* **Sprache:** Rust
* **GUI:** `eframe` / `egui`
* **Datei-Dialoge:** `rfd`
* **Video-Engine:** `FFmpeg` / `FFprobe` (Nvidia NVENC / CUDA)
