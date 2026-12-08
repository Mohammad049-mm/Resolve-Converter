use arabic_reshaper::arabic_reshape;
use unicode_bidi::BidiInfo;
use eframe::egui;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 540.0])
            .with_min_inner_size([560.0, 480.0])
            .with_app_id("resolve-converter"),
        ..Default::default()
    };
    eframe::run_native(
        "Resolve Converter",
        options,
        Box::new(|cc| {
            setup_custom_style(&cc.egui_ctx);
            Ok(Box::new(ResolveApp::default()))
        }),
    )
}

fn setup_custom_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("arabic".to_owned(), egui::FontData::from_static(include_bytes!("../NotoSansArabic-Regular.ttf")).into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().push("arabic".to_owned());
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(22.0, egui::FontFamily::Proportional));
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(15.0, egui::FontFamily::Proportional));
    style.text_styles.insert(egui::TextStyle::Button, egui::FontId::new(15.0, egui::FontFamily::Proportional));
    style.text_styles.insert(egui::TextStyle::Small, egui::FontId::new(13.0, egui::FontFamily::Proportional));
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.visuals = egui::Visuals::dark();

    let accent = egui::Color32::from_rgb(118, 185, 0);
    style.visuals.selection.bg_fill = accent;
    style.visuals.selection.stroke = egui::Stroke::new(1.5_f32, egui::Color32::WHITE);
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    ctx.set_style(style);
}

fn format_arabic(text: &str) -> String {
    let reshaped = arabic_reshape(text);
    let bidi_info = BidiInfo::new(&reshaped, None);
    if let Some(para) = bidi_info.paragraphs.first() {
        bidi_info.reorder_line(para, para.range.clone()).into_owned()
    } else {
        reshaped
    }
}


#[derive(PartialEq, Clone, Copy)]
enum QualityPreset { Ultra, Optimal, Kompakt, Klein }

impl QualityPreset {
    fn label(&self) -> &'static str {
        match self {
            QualityPreset::Ultra => "Sehr hoch / Ultra (CQ 18)",
            QualityPreset::Optimal => "Optimal / Standard (CQ 23)",
            QualityPreset::Kompakt => "Kompakt (CQ 28)",
            QualityPreset::Klein => "Sehr klein / Messenger (CQ 33)",
        }
    }
    fn cq(&self) -> u32 {
        match self {
            QualityPreset::Ultra => 18,
            QualityPreset::Optimal => 23,
            QualityPreset::Kompakt => 28,
            QualityPreset::Klein => 33,
        }
    }
}

struct ResolveApp {
    selected_files: Vec<PathBuf>,
    output_dir: Option<PathBuf>,
    status: Arc<Mutex<String>>,
    is_processing: Arc<Mutex<bool>>,
    progress: Arc<Mutex<f32>>,
    use_av1: bool,
    quality: QualityPreset,
}

impl Default for ResolveApp {
    fn default() -> Self {
        Self {
            selected_files: Vec::new(),
            output_dir: None,
            status: Arc::new(Mutex::new("Bereit. Videos auswählen oder einfach ins Fenster ziehen.".to_owned())),
            is_processing: Arc::new(Mutex::new(false)),
            progress: Arc::new(Mutex::new(0.0)),
            use_av1: true,
            quality: QualityPreset::Optimal,
        }
    }
}
impl eframe::App for ResolveApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let processing = *self.is_processing.lock().unwrap();
        if !processing {
            ctx.input(|i| {
                if !i.raw.dropped_files.is_empty() {
                    let paths: Vec<PathBuf> = i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect();
                    if !paths.is_empty() {
                        *self.progress.lock().unwrap() = 0.0;
                        *self.status.lock().unwrap() = format!("{} Video(s) geladen.", paths.len());
                        self.selected_files = paths;
                    }
                }
            });
        }

        let current_progress = *self.progress.lock().unwrap();

        egui::TopBottomPanel::bottom("status_footer")
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(24, 26, 30)).inner_margin(egui::Margin::symmetric(20, 14)))
            .show(ctx, |ui| {
                if processing || current_progress > 0.0 {
                    ui.add(egui::ProgressBar::new(current_progress).fill(egui::Color32::from_rgb(118, 185, 0)).show_percentage().animate(processing));
                    ui.add_space(6.0);
                }
                let current_status = format_arabic(&self.status.lock().unwrap());
                ui.horizontal(|ui| {
                    if processing { ui.spinner(); }
                    ui.label(egui::RichText::new(current_status).color(egui::Color32::from_rgb(220, 225, 230)));
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(30, 33, 38)).inner_margin(egui::Margin::symmetric(22, 18)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("Resolve Converter").strong().color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new("NVIDIA GPU").small().strong().color(egui::Color32::from_rgb(118, 185, 0)));
                });
                ui.add_space(12.0);

                egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(37, 41, 48)).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!processing, egui::Button::new("Videos auswählen (oder Drag & Drop)")).clicked() {
                            if let Some(paths) = rfd::FileDialog::new().add_filter("Videos", &["mp4", "mov", "mkv", "avi"]).pick_files() {
                                *self.progress.lock().unwrap() = 0.0;
                                *self.status.lock().unwrap() = format!("{} Video(s) geladen.", paths.len());
                                self.selected_files = paths;
                            }
                        }
                        if !self.selected_files.is_empty() && ui.add_enabled(!processing, egui::Button::new("Leeren")).clicked() {
                            self.selected_files.clear();
                            *self.progress.lock().unwrap() = 0.0;
                            *self.status.lock().unwrap() = "Liste geleert.".to_owned();
                        }
                    });
                    if self.selected_files.is_empty() {
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Keine Dateien ausgewählt – ziehe Videos hier hinein.").small().color(egui::Color32::GRAY));
                    } else {
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical().max_height(85.0).show(ui, |ui| {
                            for path in &self.selected_files {
                                if let Some(name) = path.file_name() { ui.label(format!("• {}", format_arabic(&name.to_string_lossy()))); }
                            }
                        });
                    }
                });

                ui.add_space(12.0);

                egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(37, 41, 48)).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add_enabled_ui(!processing, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Ausgabeordner:");
                            if ui.button("Ordner wählen").clicked() {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() { self.output_dir = Some(folder); }
                            }
                            if self.output_dir.is_some() && ui.button("Zurücksetzen").clicked() { self.output_dir = None; }
                        });
                        let out_text = match &self.output_dir {
                            Some(dir) => format!("Ziel: {}", dir.display()),
                            None => "Ziel: Gleicher Ordner wie Quelldatei".to_owned(),
                        };
                        ui.label(egui::RichText::new(out_text).small().color(egui::Color32::from_rgb(170, 175, 185)));
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label("Kompressions-Codec:");
                            ui.radio_value(&mut self.use_av1, true, "AV1");
                            ui.radio_value(&mut self.use_av1, false, "H.265 (HEVC)");
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("Qualität:");
                            egui::ComboBox::from_id_salt("quality_combo").width(240.0).selected_text(self.quality.label()).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.quality, QualityPreset::Ultra, QualityPreset::Ultra.label());
                                ui.selectable_value(&mut self.quality, QualityPreset::Optimal, QualityPreset::Optimal.label());
                                ui.selectable_value(&mut self.quality, QualityPreset::Kompakt, QualityPreset::Kompakt.label());
                                ui.selectable_value(&mut self.quality, QualityPreset::Klein, QualityPreset::Klein.label());
                            });
                        });
                    });
                });

                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    let can_run = !self.selected_files.is_empty() && !processing;
                    if ui.add_enabled(can_run, egui::Button::new("1. Für Resolve vorbereiten (DNxHR)")).clicked() {
                        self.run_batch(self.selected_files.clone(), self.output_dir.clone(), "prep", self.use_av1, self.quality.cq(), ctx.clone());
                    }
                    if ui.add_enabled(can_run, egui::Button::new(egui::RichText::new("2. Fertige Videos komprimieren (NVENC)").strong())).clicked() {
                        self.run_batch(self.selected_files.clone(), self.output_dir.clone(), "compress", self.use_av1, self.quality.cq(), ctx.clone());
                    }
                });
            });
    }
}
impl ResolveApp {
    fn run_batch(&self, files: Vec<PathBuf>, custom_out_dir: Option<PathBuf>, mode: &'static str, use_av1: bool, cq: u32, ctx: egui::Context) {
        let status = Arc::clone(&self.status);
        let is_processing = Arc::clone(&self.is_processing);
        let progress = Arc::clone(&self.progress);
        *is_processing.lock().unwrap() = true;
        *progress.lock().unwrap() = 0.0;

        thread::spawn(move || {
            let total_files = files.len();
            for (index, input) in files.iter().enumerate() {
                let file_name = input.file_name().unwrap_or_default().to_string_lossy();
                *status.lock().unwrap() = format!("Video {}/{}: {} läuft...", index + 1, total_files, file_name);
                ctx.request_repaint();

                let duration_us = get_video_duration_us(input).unwrap_or(0.0);
                let stem = input.file_stem().unwrap().to_string_lossy();
                let target_dir = custom_out_dir.as_deref().unwrap_or_else(|| input.parent().unwrap());

                let (_output, mut args) = if mode == "prep" {
                    let out = target_dir.join(format!("{}_resolve.mov", stem));
                    let cmd_args = vec![
                        "-y".to_string(), "-hwaccel".to_string(), "auto".to_string(), "-i".to_string(), input.to_string_lossy().to_string(),
                        "-c:v".to_string(), "dnxhd".to_string(), "-profile:v".to_string(), "dnxhr_sq".to_string(), "-vf".to_string(), "format=yuv422p".to_string(),
                        "-c:a".to_string(), "pcm_s16le".to_string(), out.to_string_lossy().to_string(),
                    ];
                    (out, cmd_args)
                } else {
                    let out = target_dir.join(format!("{}_komprimiert.mp4", stem));
                    let encoder = if use_av1 { "av1_nvenc" } else { "hevc_nvenc" };
                    let cmd_args = vec![
                        "-y".to_string(), "-hwaccel".to_string(), "auto".to_string(), "-i".to_string(), input.to_string_lossy().to_string(),
                        "-c:v".to_string(), encoder.to_string(), "-preset".to_string(), "p6".to_string(), "-cq".to_string(), cq.to_string(),
                        "-c:a".to_string(), "aac".to_string(), "-b:a".to_string(), "192k".to_string(), out.to_string_lossy().to_string(),
                    ];
                    (out, cmd_args)
                };

                args.insert(1, "-progress".to_string());
                args.insert(2, "pipe:1".to_string());

                match Command::new("ffmpeg").args(&args).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
                    Ok(mut process) => {
                        if let Some(stdout) = process.stdout.take() {
                            for line in BufReader::new(stdout).lines().flatten() {
                                if let Some(time_str) = line.strip_prefix("out_time_us=") {
                                    if let Ok(current_us) = time_str.trim().parse::<f32>() {
                                        if duration_us > 0.0 {
                                            let file_pct = (current_us / duration_us).clamp(0.0, 1.0);
                                            *progress.lock().unwrap() = ((index as f32 + file_pct) / (total_files as f32)).clamp(0.0, 0.99);
                                            ctx.request_repaint();
                                        }
                                    }
                                }
                            }
                        }
                        if !matches!(process.wait(), Ok(s) if s.success()) {
                            *progress.lock().unwrap() = 0.0;
                            *status.lock().unwrap() = format!("Fehler bei Datei: {}", file_name);
                            *is_processing.lock().unwrap() = false;
                            ctx.request_repaint();
                            return;
                        }
                    }
                    Err(_) => {
                        *status.lock().unwrap() = "FFmpeg konnte nicht gestartet werden.".to_owned();
                        *is_processing.lock().unwrap() = false;
                        ctx.request_repaint();
                        return;
                    }
                }
            }
            *progress.lock().unwrap() = 1.0;
            *status.lock().unwrap() = format!("Alle {} Video(s) erfolgreich verarbeitet!", total_files);
            *is_processing.lock().unwrap() = false;
            ctx.request_repaint();
        });
    }
}

fn get_video_duration_us(path: &PathBuf) -> Option<f32> {
    let output = Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"]).arg(path).output().ok()?;
    let seconds: f32 = String::from_utf8_lossy(&output.stdout).trim().parse().ok()?;
    Some(seconds * 1_000_000.0)
}