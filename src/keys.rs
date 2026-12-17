use super::*;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

const DEFAULT: [u32; 2] = [10, 9];
fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("FrameHarbor")
        .join("shortcuts.txt")
}
fn parse(text: &str) -> Option<[u32; 2]> {
    let (a, b) = text.trim().split_once(',')?;
    let pair = [a.parse().ok()?, b.parse().ok()?];
    (pair.iter().all(|v| *v <= 11) && (pair[0] == 0 || pair[0] != pair[1])).then_some(pair)
}
pub fn name(key: u32) -> String {
    if key == 0 {
        "Off".into()
    } else {
        format!("F{key}")
    }
}
pub struct Keys {
    pub open: bool,
    pub current: [u32; 2],
    draft: [u32; 2],
    pub note: String,
    tx: Sender<[u32; 2]>,
    pub rx: Receiver<Result<usize, String>>,
}
impl Keys {
    pub fn new(ctx: egui::Context) -> Self {
        let current = std::fs::read_to_string(file())
            .ok()
            .and_then(|s| parse(&s))
            .unwrap_or(DEFAULT);
        let (tx, config) = channel::<[u32; 2]>();
        let (events, rx) = channel();
        // Windows posts WM_HOTKEY to the thread that registered the combination.
        thread::spawn(move || unsafe {
            let hwnd = std::ptr::null_mut();
            let mut msg = std::mem::zeroed();
            loop {
                match config.recv_timeout(Duration::from_millis(45)) {
                    Ok(pair) => {
                        let mut errors = vec![];
                        for id in 1..=2 {
                            UnregisterHotKey(hwnd, id);
                        }
                        for (i, key) in pair.into_iter().enumerate() {
                            if key != 0
                                && RegisterHotKey(hwnd, i as i32 + 1, MOD_NOREPEAT, 0x6f + key) == 0
                            {
                                errors.push(name(key));
                            }
                        }
                        let note = if errors.is_empty() {
                            String::new()
                        } else {
                            format!(
                                "{} unavailable. Change shortcuts in Settings.",
                                errors.join(", ")
                            )
                        };
                        let _ = events.send(Err(note));
                        ctx.request_repaint();
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {}
                }
                while PeekMessageW(&mut msg, hwnd, WM_HOTKEY, WM_HOTKEY, PM_REMOVE) != 0 {
                    let _ = events.send(Ok(msg.wParam - 1));
                    ctx.request_repaint();
                }
            }
            for id in 1..=2 {
                UnregisterHotKey(hwnd, id);
            }
        });
        let _ = tx.send(current);
        Self {
            open: false,
            current,
            draft: current,
            note: String::new(),
            tx,
            rx,
        }
    }
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let mut close = false;
        egui::Window::new("Settings").open(&mut self.open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER,[0.,0.]).show(ctx,|ui|{
 ui.set_width(365.);
 ui.spacing_mut().item_spacing.y=12.;
 ui.label(RichText::new("Keyboard shortcuts").size(19.).strong());
 ui.label("These keys work across apps while FrameHarbor is open. Choose Off to release a key.");
 for(i,label)in ["Start / stop recording","Show / hide preview"].into_iter().enumerate(){
 ui.horizontal(|ui|{
 ui.label(label);
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
 egui::ComboBox::from_id_salt(i).selected_text(name(self.draft[i])).show_ui(ui,|ui|{
 for k in 0..=11{ui.selectable_value(&mut self.draft[i],k,name(k));}
 });
 });
 });
 }
 let dup=self.draft[0]!=0&&self.draft[0]==self.draft[1];
 if dup{ui.colored_label(Color32::LIGHT_RED,"Choose different keys for the two actions.");}
 else if !self.note.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.note);}
 ui.separator();
 ui.horizontal(|ui|{
 if ui.button("Restore defaults").clicked(){self.draft=DEFAULT;}
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
 if ui.add_enabled(!dup,egui::Button::new(RichText::new("Save shortcuts").color(Color32::BLACK)).fill(MINT)).clicked(){
 if std::fs::write(file(),format!("{},{}",self.draft[0],self.draft[1])).is_ok(){
 self.current=self.draft;let _=self.tx.send(self.current);close=true;
 }else{self.note="Cannot save shortcuts in LocalAppData.".into();}
 }
 });
 });
 });
        if close {
            self.open = false
        }
        if !self.open {
            self.draft = self.current;
        }
    }
}
#[test]
fn valid_shortcuts() {
    assert_eq!(parse("10,9"), Some(DEFAULT));
    assert_eq!(parse("0,0"), Some([0, 0]));
    for bad in ["1,1", "12,2", "x,1"] {
        assert_eq!(parse(bad), None)
    }
}
