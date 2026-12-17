use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
#[derive(Clone, Debug)]
pub struct Source {
    pub title: String,
    pub handle: usize,
    pub pid: u32,
}
impl Source {
    pub fn spec(&self) -> String {
        if self.pid == 0 {
            format!("hmonitor={}", self.handle)
        } else {
            format!("hwnd={}", self.handle)
        }
    }
    pub fn valid(&self) -> bool {
        if self.pid == 0 {
            return sources()
                .iter()
                .any(|s| s.pid == 0 && s.handle == self.handle);
        }
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(self.handle as HWND, &mut pid);
            pid == self.pid && IsIconic(self.handle as HWND) == 0
        }
    }
}
unsafe extern "system" fn monitor(h: HMONITOR, _: HDC, r: *mut RECT, p: LPARAM) -> BOOL {
    let v = &mut *(p as *mut Vec<Source>);
    let rect = *r;
    v.push(Source {
        title: format!(
            "Display {}   •   {} × {}",
            v.len() + 1,
            rect.right - rect.left,
            rect.bottom - rect.top
        ),
        handle: h as usize,
        pid: 0,
    });
    1
}
unsafe extern "system" fn window(h: HWND, p: LPARAM) -> BOOL {
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != std::process::id()
        && IsWindowVisible(h) != 0
        && GetWindowLongW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW as i32 == 0
    {
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), 512);
        if n > 0 {
            let title = String::from_utf16_lossy(&buf[..n as usize]);
            if title != "Program Manager" {
                (*(p as *mut Vec<Source>)).push(Source {
                    title,
                    handle: h as usize,
                    pid,
                });
            }
        }
    }
    1
}
pub fn sources() -> Vec<Source> {
    let mut v = Vec::<Source>::new();
    let p = &mut v as *mut _ as isize;
    unsafe {
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(monitor), p);
        EnumWindows(Some(window), p);
    }
    v
}
#[test]
fn uses_handles_only() {
    let mut s = Source {
        title: "Teams: [abc], foo".into(),
        handle: 123,
        pid: 42,
    };
    assert_eq!(s.spec(), "hwnd=123");
    s.pid = 0;
    assert_eq!(s.spec(), "hmonitor=123")
}
