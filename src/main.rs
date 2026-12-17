#![windows_subsystem = "windows"]
mod audio;
mod session;
mod source;
mod ui;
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
    query: String,
    windows: bool,
    queued: bool,
    logo: Option<egui::TextureHandle>,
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
            query: String::new(),
            windows: true,
            queued: false,
            logo: None,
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
            let start = self.queued && result.is_ok() && !self.close;
            self.queued = false;
            self.message = result.unwrap_or_else(|e| e);
            if start {
                self.start(true);
            }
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
                        "Preview only. Audio starts when you record."
                    }
                    .into();
                }
            }
        }
        self.render(ctx, busy);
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
                .with_inner_size([1050., 660.])
                .with_min_inner_size([860., 600.]),
            ..Default::default()
        },
        Box::new(|cc| {
            ui::theme(&cc.egui_ctx);
            Ok(Box::new(Studio::default()))
        }),
    )
}
