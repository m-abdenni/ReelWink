#![windows_subsystem = "windows"]
mod audio;
mod session;
mod source;
use eframe::egui::{self, Color32, RichText};
use session::{Session, Settings};
use std::{path::PathBuf, sync::atomic::Ordering, thread, time::Duration};
const MINT: Color32 = Color32::from_rgb(86, 222, 193);
struct Studio {
    sources: Vec<source::Source>,
    selected: Option<usize>,
    settings: Settings,
    session: Option<Session>,
    finishing: Option<thread::JoinHandle<Result<String, String>>>,
    texture: Option<egui::TextureHandle>,
    message: String,
    close: bool,
}
impl Default for Studio {
    fn default() -> Self {
        let folder = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default())
            .join("Videos")
            .join("FrameHarbor");
        Self {
            sources: source::sources(),
            selected: None,
            settings: Settings {
                folder: folder.display().to_string(),
                fps: 30,
                height: 1080,
                quality: 22,
                cursor: true,
                mic: false,
                desktop: true,
                gain: [1., 1.],
            },
            session: None,
            finishing: None,
            texture: None,
            message: "Choose a source and preview it before recording.".into(),
            close: false,
        }
    }
}
impl Studio {
    fn start(&mut self, record: bool) {
        if let Some(src) = self.selected.and_then(|i| self.sources.get(i)) {
            self.texture = None;
            match Session::start(src, &self.settings, record) {
                Ok(session) => {
                    self.session = Some(session);
                    self.message = "Waiting for video…".into()
                }
                Err(e) => self.message = e,
            }
        }
    }
    fn stop(&mut self) {
        if let Some(session) = self.session.take() {
            self.texture = None;
            self.message = "Closing capture and saving…".into();
            self.finishing = Some(session.finish());
        }
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.finishing.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self
                .finishing
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("Worker stopped unexpectedly".into()));
            if result.is_err() {
                self.close = false
            }
            self.message = result.unwrap_or_else(|e| e);
        }
        if self.session.as_mut().is_some_and(|s| s.ended()) {
            self.stop()
        }
        if self.close && self.finishing.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let active = self.session.is_some();
        let busy = active || self.finishing.is_some();
        if busy {
            ctx.request_repaint_after(Duration::from_millis(100));
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.close = true;
                self.stop();
                return;
            }
        }
        if let Some(s) = &self.session {
            if let Some(data) = s.frame.lock().unwrap().take() {
                let image = egui::ColorImage::from_rgb(session::SIZE, &data);
                if let Some(tex) = self.texture.as_mut() {
                    tex.set(image, Default::default())
                } else {
                    self.texture = Some(ctx.load_texture("monitor", image, Default::default()));
                    self.message = if s.recording {
                        "Recording to local disk"
                    } else {
                        "Video preview • Stop preview to change settings or record"
                    }
                    .into();
                }
            }
        }
        egui::TopBottomPanel::top("brand").show(ctx, |ui| {
            ui.add_space(10.);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("◧  FrameHarbor").color(MINT).strong());
                ui.separator();
                ui.label("Recording studio");
                if let Some(s) = &self.session {
                    let t = s.started.elapsed().as_secs();
                    ui.colored_label(
                        if s.recording {
                            Color32::LIGHT_RED
                        } else {
                            MINT
                        },
                        format!(
                            "●  {}    {:02}:{:02}:{:02}",
                            if s.recording { "REC" } else { "PREVIEW" },
                            t / 3600,
                            t / 60 % 60,
                            t % 60
                        ),
                    );
                }
            });
            ui.add_space(10.);
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(7.);
            ui.label(&self.message);
            ui.add_space(7.);
        });
        egui::SidePanel::right("controls")
            .exact_width(272.)
            .resizable(false)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8., 10.);
                ui.add_space(10.);
                ui.heading("Output");
                ui.add_enabled_ui(!busy, |ui| {
                    let s = &mut self.settings;
                    ui.horizontal(|ui| {
                        for h in [720, 1080, 1440] {
                            ui.selectable_value(&mut s.height, h, format!("{h}p"));
                        }
                    });
                    ui.horizontal(|ui| {
                        for fps in [15, 30, 60] {
                            ui.selectable_value(&mut s.fps, fps, format!("{fps} fps"));
                        }
                    });
                    ui.horizontal(|ui| {
                        for (v, name) in [(27, "Compact"), (22, "Balanced"), (18, "High")] {
                            ui.selectable_value(&mut s.quality, v, name);
                        }
                    });
                    ui.checkbox(&mut s.cursor, "Include cursor");
                    ui.separator();
                    ui.heading("Audio mixer");
                    for (i, (name, on)) in [
                        ("Desktop • all apps", &mut s.desktop),
                        ("Microphone", &mut s.mic),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        ui.checkbox(on, name);
                        ui.add_enabled(
                            *on,
                            egui::Slider::new(&mut s.gain[i], 0.0..=1.5).text("gain"),
                        );
                    }
                    ui.separator();
                    ui.label("Save MP4 to");
                    ui.text_edit_singleline(&mut s.folder);
                });
                if ui.button("Open folder").clicked() {
                    let dir = PathBuf::from(&self.settings.folder);
                    if dir.is_absolute() && std::fs::create_dir_all(&dir).is_ok() {
                        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                    }
                }
                ui.separator();
                if busy {
                    if ui
                        .add_enabled(
                            active,
                            egui::Button::new("■   Stop")
                                .min_size(egui::vec2(248., 42.))
                                .fill(Color32::from_rgb(158, 47, 63)),
                        )
                        .clicked()
                    {
                        self.stop()
                    }
                } else {
                    ui.add_enabled_ui(self.selected.is_some(), |ui| {
                        if ui
                            .add_sized([248., 34.], egui::Button::new("Preview video"))
                            .clicked()
                        {
                            self.start(false)
                        }
                        if ui
                            .add_sized(
                                [248., 42.],
                                egui::Button::new(
                                    RichText::new("●   Start recording")
                                        .strong()
                                        .color(Color32::BLACK),
                                )
                                .fill(MINT),
                            )
                            .clicked()
                        {
                            self.start(true)
                        }
                    });
                }
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.);
            let w = ui
                .available_width()
                .min((ui.available_height() - 190.).max(140.) * 16. / 9.);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(w, w * 9. / 16.), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, 6., Color32::from_rgb(10, 14, 22));
            if let Some(tex) = &self.texture {
                ui.painter().image(
                    tex.id(),
                    rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                    Color32::WHITE,
                );
            } else {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if busy {
                        "Waiting for capture…"
                    } else {
                        "Select a window or display below"
                    },
                    egui::FontId::proportional(17.),
                    Color32::LIGHT_GRAY,
                );
            }
            if let Some(s) = &self.session {
                for (input, _) in &s.inputs {
                    ui.add(
                        egui::ProgressBar::new(
                            (input.peak.load(Ordering::Relaxed) as f32 / 100.).min(1.),
                        )
                        .fill(MINT)
                        .text(
                            if input.path.to_string_lossy().ends_with("mic.pcm") {
                                "Mic"
                            } else {
                                "Desktop"
                            },
                        ),
                    );
                }
            }
            ui.horizontal(|ui| {
                ui.heading("Sources");
                if ui
                    .add_enabled(!busy, egui::Button::new("Refresh"))
                    .clicked()
                {
                    self.sources = source::sources();
                    self.selected = None;
                }
            });
            ui.label("Keep the meeting window restored. Other apps can cover it.");
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    for (i, s) in self.sources.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.selected,
                            Some(i),
                            format!(
                                "{}   {}",
                                if s.pid == 0 { "SCREEN" } else { "WINDOW" },
                                s.title
                            ),
                        );
                    }
                });
            });
        });
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "FrameHarbor",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(
                    eframe::icon_data::from_png_bytes(include_bytes!("../assets/frameharbor.png"))
                        .expect("embedded icon"),
                )
                .with_inner_size([1060., 730.])
                .with_min_inner_size([830., 650.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.visuals = egui::Visuals::dark();
            style.visuals.selection.bg_fill = Color32::from_rgb(26, 99, 94);
            style.spacing.button_padding = egui::vec2(9., 6.);
            cc.egui_ctx.set_style(style);
            Ok(Box::new(Studio::default()))
        }),
    )
}
