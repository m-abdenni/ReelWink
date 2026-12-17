use super::*;
use egui::{
    pos2, vec2, Align, Align2, Button, Context, FontId, Frame, Layout, Rect, Sense, Stroke, Ui,
};
const BG: Color32 = Color32::from_rgb(19, 24, 32);
const PANEL: Color32 = Color32::from_rgb(28, 34, 44);
const MUTED: Color32 = Color32::from_rgb(169, 184, 199);
const INK: Color32 = Color32::from_rgb(238, 243, 250);
const CORAL: Color32 = Color32::from_rgb(255, 111, 125);
const EDIT: Color32 = Color32::from_rgb(11, 16, 23);
const ACTIVE: Color32 = Color32::from_rgb(27, 76, 73);
pub fn theme(ctx: &Context) {
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("Segoe UI".into(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "Segoe UI".into());
        ctx.set_fonts(fonts);
    }
    let mut s = (*ctx.style()).clone();
    s.visuals = egui::Visuals::dark();
    s.visuals.panel_fill = BG;
    s.visuals.extreme_bg_color = EDIT;
    s.visuals.selection.bg_fill = ACTIVE;
    s.visuals.selection.stroke = Stroke::new(1.5_f32, MINT);
    s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(44, 54, 68);
    s.visuals.widgets.inactive.fg_stroke = Stroke::new(1.5_f32, INK);
    s.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, INK);
    s.visuals.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgb(52, 62, 76));
    s.spacing.item_spacing = vec2(8., 8.);
    s.spacing.button_padding = vec2(10., 6.);
    s.spacing.interact_size.y = 26.;
    s.spacing.icon_width = 18.;
    for kind in [egui::TextStyle::Body, egui::TextStyle::Button] {
        s.text_styles.insert(kind, FontId::proportional(14.));
    }
    for w in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
        &mut s.visuals.widgets.open,
    ] {
        w.corner_radius = egui::CornerRadius::same(8);
    }
    s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 76, 91);
    s.visuals.widgets.active.weak_bg_fill = ACTIVE;
    s.visuals.window_fill = PANEL;
    s.visuals.window_corner_radius = egui::CornerRadius::same(12);
    s.visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(62, 80, 99));
    s.spacing.window_margin = egui::Margin::same(20);
    ctx.set_style(s)
}
fn heading(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(18.).strong());
}
fn choices<T: Copy + PartialEq>(ui: &mut Ui, label: &str, val: &mut T, options: [(T, &str); 3]) {
    ui.label(RichText::new(label).color(MUTED));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let width = (ui.available_width() - 8.) / 3.;
        for (v, t) in options {
            let on = *val == v;
            let mut b = Button::new(RichText::new(t).color(if on { MINT } else { INK }))
                .min_size(vec2(width, 30.));
            if on {
                b = b.fill(ACTIVE).stroke(Stroke::NONE);
            }
            if ui.add(b).clicked() {
                *val = v
            }
        }
    });
}
fn visible(src: &source::Source, windows: bool, q: &str) -> bool {
    (src.pid != 0) == windows && src.title.to_lowercase().contains(q)
}
impl Studio {
    fn controls(&mut self, ui: &mut Ui, busy: bool) {
        ui.spacing_mut().item_spacing.y = 5.;
        let s = &mut self.settings;
        heading(ui, "Video");
        ui.add_enabled_ui(!busy, |ui| {
            choices(
                ui,
                "Resolution",
                &mut s.height,
                [(720, "720p"), (1080, "1080p"), (1440, "1440p")],
            );
            choices(
                ui,
                "Frame rate",
                &mut s.fps,
                [(15, "15 fps"), (30, "30 fps"), (60, "60 fps")],
            );
            choices(
                ui,
                "Quality",
                &mut s.quality,
                [(27, "Compact"), (22, "Balanced"), (18, "High")],
            );
            ui.checkbox(&mut s.cursor, "Show mouse pointer");
        });
        ui.separator();
        heading(ui, "Audio mixer");
        for (i, (on, label)) in [
            (&mut s.desktop, "Desktop audio"),
            (&mut s.mic, "Microphone"),
        ]
        .into_iter()
        .enumerate()
        {
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(on, label);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.colored_label(
                            if *on { MINT } else { MUTED },
                            if *on {
                                format!("{:.0}%", s.gain[i] * 100.)
                            } else {
                                "Off".into()
                            },
                        );
                    });
                });
                ui.visuals_mut().slider_trailing_fill = true;
                ui.spacing_mut().slider_width = ui.available_width();
                ui.add_enabled(
                    *on,
                    egui::Slider::new(&mut s.gain[i], 0.0..=1.5).show_value(false),
                )
                .on_hover_text("Adjust volume up to 150%");
            });
            if let Some(input) = self.session.as_ref().and_then(|session| {
                session.inputs.iter().find(|(a, _)| {
                    a.path.to_string_lossy().ends_with(if i == 1 {
                        "mic.pcm"
                    } else {
                        "desktop.pcm"
                    })
                })
            }) {
                ui.add(
                    egui::ProgressBar::new(
                        (input.0.peak.load(Ordering::Relaxed) as f32 / 100.).min(1.),
                    )
                    .desired_height(5.)
                    .fill(MINT),
                );
            }
        }
        ui.colored_label(MUTED, "Desktop audio includes other apps.");
        ui.separator();
        ui.horizontal(|ui| {
            heading(ui, "Save to");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Open folder").clicked() {
                    let dir = PathBuf::from(&s.folder);
                    if !dir.is_absolute()
                        || std::fs::create_dir_all(&dir).is_err()
                        || std::process::Command::new("explorer.exe")
                            .arg(dir)
                            .spawn()
                            .is_err()
                    {
                        self.message = "Cannot open folder. Check the full path.".into()
                    }
                }
            });
        });
        ui.add_enabled(
            !busy,
            egui::TextEdit::singleline(&mut s.folder)
                .desired_width(f32::INFINITY)
                .margin(8),
        )
        .on_hover_text(&s.folder);
    }
    fn picker(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            heading(ui, "Sources");
            for (kind, name) in [(true, "Windows"), (false, "Displays")] {
                if ui.selectable_label(self.windows == kind, name).clicked() && self.windows != kind
                {
                    self.windows = kind;
                    self.query.clear();
                    self.selected = None;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Refresh").clicked() {
                    let old = self.selected.and_then(|i| self.sources.get(i)).cloned();
                    self.sources = source::sources();
                    self.selected = old.and_then(|o| {
                        self.sources
                            .iter()
                            .position(|s| s.pid == o.pid && s.handle == o.handle)
                    });
                }
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search")
                        .desired_width(ui.available_width().min(175.) - 16.)
                        .margin(6),
                );
                if response.changed() {
                    self.selected = None;
                }
            });
        });
        let query = self.query.trim().to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("sources")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                let mut count = 0;
                for (i, src) in self
                    .sources
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| visible(s, self.windows, &query))
                {
                    count += 1;
                    let selected = self.selected == Some(i);
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click());
                    if selected || response.hovered() || response.has_focus() {
                        ui.painter()
                            .rect_filled(rect, 5., if selected { ACTIVE } else { PANEL });
                    }
                    let color = if selected { MINT } else { MUTED };
                    let icon =
                        Rect::from_center_size(rect.left_center() + vec2(20., 0.), vec2(17., 13.));
                    ui.painter().rect_stroke(
                        icon,
                        2.,
                        Stroke::new(1.5_f32, color),
                        egui::StrokeKind::Inside,
                    );
                    if self.windows {
                        ui.painter().hline(
                            icon.x_range(),
                            icon.top() + 4.,
                            Stroke::new(1.0_f32, color),
                        );
                    } else {
                        ui.painter().hline(
                            icon.x_range().shrink(4.),
                            icon.bottom() + 3.,
                            Stroke::new(1.5_f32, color),
                        );
                    }
                    let galley = ui.fonts(|f| {
                        f.layout_no_wrap(
                            src.title.clone(),
                            FontId::proportional(14.),
                            if selected { MINT } else { INK },
                        )
                    });
                    ui.painter()
                        .with_clip_rect(rect.intersect(ui.clip_rect()))
                        .galley(
                            rect.left_center() + vec2(40., -galley.size().y / 2.),
                            galley,
                            INK,
                        );
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(&src.title)
                        .clicked()
                    {
                        self.selected = Some(i);
                        self.message = if self.windows {
                            "Keep this window restored. Other apps can cover it."
                        } else {
                            "Everything visible on this display will be recorded."
                        }
                        .into();
                    }
                }
                if count == 0 {
                    ui.colored_label(MUTED, "No matches. Clear the search or refresh sources.");
                }
            });
    }
    pub(super) fn render(&mut self, ctx: &Context, busy: bool) {
        let rec = self.session.as_ref().is_some_and(|s| s.recording);
        let preview = self.session.is_some() && !rec;
        let mut eye_clicked = false;
        let old_cursor = self.settings.cursor;
        let before = self.selected.map(|i| self.sources[i].handle);
        let saving = self.finishing.is_some();
        let t = self
            .session
            .as_ref()
            .map_or(0, |s| s.started.elapsed().as_secs());
        let logo = self.logo.get_or_insert_with(|| {
            let icon =
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/frameharbor.png"))
                    .unwrap();
            ctx.load_texture(
                "brand",
                egui::ColorImage::from_rgba_unmultiplied([256, 256], &icon.rgba),
                Default::default(),
            )
        });
        egui::TopBottomPanel::top("brand")
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.image((logo.id(), vec2(34., 34.)));
                    ui.label(RichText::new("FrameHarbor").size(21.).strong());
                    ui.separator();
                    if ui
                        .button("Settings")
                        .on_hover_text("Configure keyboard shortcuts")
                        .clicked()
                    {
                        self.keys.open = true;
                    }
                    if !self.keys.note.is_empty() {
                        ui.colored_label(CORAL, &self.keys.note);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:02}:{:02}:{:02}",
                                t / 3600,
                                t / 60 % 60,
                                t % 60
                            ))
                            .monospace()
                            .size(19.),
                        );
                        ui.separator();
                        ui.colored_label(
                            if rec { CORAL } else { MUTED },
                            if rec {
                                "Recording"
                            } else if preview {
                                "Preview"
                            } else if saving {
                                "Finishing"
                            } else {
                                "Idle"
                            },
                        );
                    });
                });
            });
        egui::TopBottomPanel::bottom("transport")
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let title = if rec {
                            "    Stop recording"
                        } else if saving {
                            "Please wait…"
                        } else {
                            "    Start recording"
                        };
                        let primary =
                            Button::new(RichText::new(title).size(16.).strong().color(EDIT))
                                .fill(if rec { CORAL } else { MINT })
                                .min_size(vec2(194., 42.));
                        let button = ui.add_enabled(!saving && self.selected.is_some(), primary);
                        if !saving {
                            let center = button.rect.left_center() + vec2(27., 0.);
                            if rec {
                                ui.painter().rect_filled(
                                    Rect::from_center_size(center, vec2(11., 11.)),
                                    2.,
                                    EDIT,
                                );
                            } else {
                                ui.painter().circle_filled(center, 6., EDIT);
                            }
                        }
                        if button.clicked() {
                            self.toggle_record();
                        }
                        if self.keys.current[0] != 0 {
                            ui.label(
                                RichText::new(keys::name(self.keys.current[0]))
                                    .monospace()
                                    .color(MUTED),
                            );
                        }
                        ui.add_space(12.);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(&self.message).color(MUTED))
                                    .truncate(),
                            )
                            .on_hover_text(&self.message);
                        });
                    });
                });
            });
        egui::SidePanel::right("settings")
            .exact_width(310.)
            .resizable(false)
            .frame(Frame::new().fill(PANEL).inner_margin(14))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .show(ui, |ui| self.controls(ui, rec || saving));
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(14))
            .show(ctx, |ui| {
                let title = self
                    .selected
                    .map(|i| self.sources[i].title.as_str())
                    .unwrap_or("Preview");
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if preview
                            && self.texture.is_some()
                            && ui
                                .button(if self.expanded {
                                    "Show sources"
                                } else {
                                    "Expand"
                                })
                                .clicked()
                        {
                            self.expanded = !self.expanded;
                        }
                        let visible = self.show_preview;
                        let response = ui.add_enabled(
                            !saving,
                            Button::new("").min_size(vec2(44., 30.)).fill(if visible {
                                ACTIVE
                            } else {
                                Color32::from_rgb(47, 57, 72)
                            }),
                        );
                        let center = response.rect.center();
                        let ink = if visible { MINT } else { INK };
                        let path = (0..=32)
                            .map(|i| {
                                let a = i as f32 * std::f32::consts::TAU / 32.;
                                center + vec2(10. * a.cos(), 6. * a.sin() * a.sin().abs())
                            })
                            .collect();
                        ui.painter()
                            .add(egui::Shape::closed_line(path, Stroke::new(1.6_f32, ink)));
                        ui.painter().circle_filled(center, 3., ink);
                        if !visible {
                            ui.painter().line_segment(
                                [center - vec2(9., 8.), center + vec2(9., 8.)],
                                Stroke::new(2.0_f32, ink),
                            );
                        }
                        let mut tip = if visible {
                            "Hide preview"
                        } else {
                            "Show preview"
                        }
                        .to_owned();
                        if self.keys.current[1] != 0 {
                            tip += &format!("  ({})", keys::name(self.keys.current[1]));
                        }
                        eye_clicked = response.on_hover_text(tip).clicked();
                        ui.colored_label(
                            MUTED,
                            format!(
                                "MP4   /   {}p   /   {} fps",
                                self.settings.height, self.settings.fps
                            ),
                        );
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(title).size(18.).strong())
                                    .truncate(),
                            )
                            .on_hover_text(title);
                        });
                    });
                });
                let w = ui.available_width();
                let h = if rec || saving || self.expanded {
                    ui.available_height()
                } else {
                    (ui.available_height() - 183.).min(w * 9. / 16.).max(130.)
                };
                let (r, area) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 8., EDIT);
                let c = r.center();
                if let Some(tex) = &self.texture {
                    let width = w.min(h * 16. / 9.);
                    p.image(
                        tex.id(),
                        Rect::from_center_size(c, vec2(width, width * 9. / 16.)),
                        Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                        Color32::WHITE,
                    );
                } else {
                    let center = c - vec2(0., 30.);
                    let screen = Rect::from_center_size(center, vec2(62., 42.));
                    p.rect_stroke(
                        screen,
                        6.,
                        Stroke::new(2.0_f32, MINT),
                        egui::StrokeKind::Inside,
                    );
                    p.circle_filled(center, 7., CORAL);
                    p.line_segment(
                        [
                            screen.center_bottom(),
                            screen.center_bottom() + vec2(0., 6.),
                        ],
                        Stroke::new(2.0_f32, MINT),
                    );
                    p.hline(
                        center.x - 12. ..=center.x + 12.,
                        center.y + 27.,
                        Stroke::new(2.0_f32, MINT),
                    );
                    let (a, b) = if saving {
                        ("Finishing capture", "Please keep FrameHarbor open.")
                    } else if !self.show_preview && self.selected.is_some() {
                        (
                            "Preview hidden",
                            if rec {
                                "Recording continues."
                            } else {
                                "Use the eye button to show the source."
                            },
                        )
                    } else if busy {
                        ("Waiting for video", "Keep the source window restored.")
                    } else if self.selected.is_some() {
                        (
                            "Source selected",
                            "Use the eye button to restart the preview.",
                        )
                    } else {
                        ("Choose a source", "Select a window or display below.")
                    };
                    p.text(
                        c + vec2(0., 24.),
                        Align2::CENTER_CENTER,
                        a,
                        FontId::proportional(20.),
                        INK,
                    );
                    p.text(
                        c + vec2(0., 49.),
                        Align2::CENTER_CENTER,
                        b,
                        FontId::proportional(14.),
                        MUTED,
                    );
                }
                if preview
                    && self.texture.is_some()
                    && area
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(if self.expanded {
                            "Show sources"
                        } else {
                            "Expand preview"
                        })
                        .clicked()
                {
                    self.expanded = !self.expanded;
                }
                if !rec && !saving && !self.expanded {
                    ui.add_space(7.);
                    self.picker(ui);
                }
            });
        if eye_clicked {
            self.toggle_preview();
        } else if before != self.selected.map(|i| self.sources[i].handle)
            || old_cursor != self.settings.cursor
        {
            self.sync_preview();
        }
    }
}
#[test]
fn filters_sources_by_type_and_title() {
    let s = source::Source {
        title: "MS Teams".into(),
        pid: 1,
        handle: 2,
    };
    assert!(visible(&s, true, "teams"));
    assert!(!visible(&s, false, "teams"));
    assert!(!visible(&s, true, "zoom"));
}
