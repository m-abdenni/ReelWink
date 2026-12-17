use crate::{audio, source::Source};
use std::{
    fs,
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{atomic::Ordering, Arc, Mutex},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
pub type Frame = Arc<Mutex<Option<Vec<u8>>>>;
pub const SIZE: [usize; 2] = [1280, 720];
#[derive(Clone)]
pub struct Settings {
    pub folder: String,
    pub fps: u32,
    pub height: u32,
    pub quality: u32,
    pub cursor: bool,
    pub desktop: bool,
    pub mic: bool,
    pub gain: [f32; 2],
}
fn ffmpeg() -> Result<Command, String> {
    let mut c = Command::new(
        std::env::current_exe()
            .map_err(err)?
            .with_file_name("ffmpeg.exe"),
    );
    c.creation_flags(0x08000000).args([
        "-hide_banner",
        "-loglevel",
        if cfg!(test) { "verbose" } else { "error" },
        "-nostats",
        "-n",
    ]);
    Ok(c)
}
fn err(e: std::io::Error) -> String {
    e.to_string()
}
pub struct Session {
    pub child: Child,
    encoder: Option<(
        Child,
        Arc<std::sync::atomic::AtomicBool>,
        thread::JoinHandle<()>,
    )>,
    pub frame: Frame,
    pub inputs: Vec<(audio::Input, f32)>,
    pub started: Instant,
    pub recording: bool,
    base: PathBuf,
    log: PathBuf,
}
fn graph(spec: &str, s: &Settings, record: bool) -> String {
    let (fps, h, fmt) = if record {
        (s.fps, s.height, "yuv420p")
    } else {
        (15, SIZE[1] as u32, "rgb24")
    };
    let w = h * 16 / 9;
    format!("gfxcapture={spec}:capture_cursor={}:max_framerate={fps},hwdownload,format=bgra,scale={w}:{h}:flags=lanczos:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,format={fmt}[p]",s.cursor as u8)
}
impl Session {
    pub fn ended(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
            || self
                .encoder
                .as_mut()
                .is_some_and(|(enc, _, _)| !matches!(enc.try_wait(), Ok(None)))
    }
    pub fn start(source: &Source, s: &Settings, recording: bool) -> Result<Self, String> {
        if !source.valid() {
            return Err("Restore the selected window or refresh sources.".into());
        }
        let dir = PathBuf::from(&s.folder);
        if !dir.is_absolute() {
            return Err("Enter an absolute output folder.".into());
        }
        fs::create_dir_all(&dir).map_err(err)?;
        let base = dir.join(format!(
            "FrameHarbor-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
        ));
        let log = base.with_extension("log");
        let mut cmd = ffmpeg()?;
        cmd.args(["-filter_complex", &graph(&source.spec(), s, recording)]);
        cmd.args([
            "-map",
            "[p]",
            "-fps_mode",
            "passthrough",
            "-flush_packets",
            "1",
            "-c:v",
            "rawvideo",
            "-threads",
            "1",
            "-f",
            "rawvideo",
            "pipe:1",
        ]);
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(fs::File::create_new(&log).map_err(err)?)
            .spawn()
            .map_err(|e| format!("Cannot launch ffmpeg.exe: {e}"))?;
        let started = Instant::now();
        let mut pipe = child.stdout.take().unwrap();
        let mut encoder = None;
        if recording {
            let fps = s.fps;
            let h = s.height;
            let w = h * 16 / 9;
            let mut cmd = ffmpeg()?;
            cmd.args([
                "-f",
                "rawvideo",
                "-pix_fmt",
                "yuv420p",
                "-video_size",
                &format!("{w}x{h}"),
                "-framerate",
                &fps.to_string(),
                "-i",
                "pipe:0",
                "-filter_complex",
                "[0:v]split=2[v][thumb];[thumb]fps=10,scale=1280:720:flags=lanczos,format=rgb24[p]",
                "-map",
                "[v]",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                &s.quality.to_string(),
                "-flush_packets",
                "1",
            ])
            .arg(base.with_extension("mkv"))
            .args([
                "-map", "[p]", "-c:v", "rawvideo", "-threads", "1", "-f", "rawvideo", "pipe:1",
            ]);
            let mut enc = match cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(c) => c,
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(err(e));
                }
            };
            let latest = Arc::new(Mutex::new(None::<Arc<Vec<u8>>>));
            let sink = latest.clone();
            let mut raw = pipe;
            thread::spawn(move || loop {
                let mut pixels = vec![0; (w * h * 3 / 2) as usize];
                if raw.read_exact(&mut pixels).is_err() {
                    break;
                }
                *sink.lock().unwrap() = Some(Arc::new(pixels));
            });
            pipe = enc.stdout.take().unwrap();
            let mut stdin = enc.stdin.take().unwrap();
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let done = stop.clone();
            // The compositor may go quiet on a static slide. Maintain the recording clock independently.
            let feeder = thread::spawn(move || {
                let mut count = 0u64;
                loop {
                    let due = (started.elapsed().as_secs_f64() * fps as f64) as u64;
                    let frame = latest.lock().unwrap().clone();
                    if let Some(frame) = frame {
                        if count <= due {
                            if stdin.write_all(&frame).is_err() {
                                break;
                            }
                            count += 1;
                            if !done.load(Ordering::Relaxed) {
                                continue;
                            }
                        }
                    }
                    if done.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(std::time::Duration::from_millis(3));
                }
            });
            encoder = Some((enc, stop, feeder));
        }
        let frame = Frame::default();
        let output = frame.clone();
        thread::spawn(move || loop {
            let mut pixels = vec![0; SIZE[0] * SIZE[1] * 3];
            if pipe.read_exact(&mut pixels).is_err() {
                break;
            }
            *output.lock().unwrap() = Some(pixels);
        });
        let mut session = Self {
            encoder,
            child,
            frame,
            inputs: vec![],
            started,
            recording,
            base,
            log,
        };
        if recording {
            for (i, on) in [s.desktop, s.mic].into_iter().enumerate() {
                if on {
                    let path =
                        session
                            .base
                            .with_extension(if i == 0 { "desktop.pcm" } else { "mic.pcm" });
                    match audio::capture(i == 1, path, started) {
                        Ok(input) => session.inputs.push((input, s.gain[i])),
                        Err(e) => {
                            let _ = session.finish();
                            return Err(format!("Audio device: {e}"));
                        }
                    }
                }
            }
        }
        Ok(session)
    }
    pub fn finish(mut self) -> thread::JoinHandle<Result<String, String>> {
        let early = self.child.try_wait().ok().flatten();
        if early.is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        if let Some((_, stop, _)) = &self.encoder {
            stop.store(true, Ordering::Relaxed);
        }
        let mut tracks = vec![];
        let mut warning = false;
        for (input, gain) in self.inputs {
            drop(input.stream);
            warning |=
                input.failed.load(Ordering::Relaxed) || !matches!(input.writer.join(), Ok(Ok(())));
            tracks.push((input.path, input.rate, input.channels, gain));
        }
        thread::spawn(move || {
            let ok = if let Some((mut enc, _, feeder)) = self.encoder {
                let start = Instant::now();
                let status = loop {
                    if let Some(status) = enc.try_wait().map_err(err)? {
                        break status.success();
                    }
                    if start.elapsed().as_secs() > 30 {
                        let _ = enc.kill();
                        let _ = enc.wait();
                        break false;
                    }
                    thread::sleep(std::time::Duration::from_millis(50));
                };
                let _ = feeder.join();
                status
            } else {
                early.is_none_or(|x| x.success())
            };
            let message = fs::read_to_string(&self.log).unwrap_or_default();
            if cfg!(test) {
                println!("{}", message);
            }
            if !ok {
                return Err(format!(
                    "Capture stopped. {}  See {}",
                    message.chars().take(240).collect::<String>(),
                    self.log.display()
                ));
            }
            let _ = fs::remove_file(&self.log);
            if !self.recording {
                return Ok("Preview closed".into());
            }
            let video = self.base.with_extension("mkv");
            let result = self.base.with_extension("mp4");
            let mut cmd = ffmpeg()?;
            cmd.arg("-i").arg(&video);
            let mut filters = String::new();
            let mut labels = String::new();
            let mut n = 0;
            for (path, rate, channels, gain) in &tracks {
                if fs::metadata(path).map_err(err)?.len() == 0 {
                    warning = true;
                    continue;
                }
                n += 1;
                cmd.args([
                    "-f",
                    "s16le",
                    "-ar",
                    &rate.to_string(),
                    "-ac",
                    &channels.to_string(),
                    "-i",
                ])
                .arg(path);
                filters += &format!("[{n}:a]volume={gain},aresample=48000[a{n}];");
                labels += &format!("[a{n}]");
            }
            if n > 0 {
                filters +=
                    &format!("{labels}amix=inputs={n}:normalize=0,alimiter=limit=0.95,apad[mix]");
                cmd.args([
                    "-filter_complex",
                    &filters,
                    "-map",
                    "[mix]",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-ac",
                    "2",
                    "-shortest",
                ]);
            }
            let output = cmd
                .args(["-map", "0:v", "-c:v", "copy", "-movflags", "+faststart"])
                .arg(&result)
                .output()
                .map_err(err)?;
            if !output.status.success() {
                return Err(format!(
                    "Kept source files. {}",
                    String::from_utf8_lossy(&output.stderr)
                        .chars()
                        .take(250)
                        .collect::<String>()
                ));
            }
            let _ = fs::remove_file(video);
            for (path, ..) in tracks {
                let _ = fs::remove_file(path);
            }
            Ok(format!(
                "Saved {}{}",
                result.display(),
                if warning {
                    " • Check audio, a device was silent or dropped samples."
                } else {
                    ""
                }
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    #[test]
    #[ignore = "opens a temporary test window and captures only that window"]
    fn own_window() {
        unsafe {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let label: Vec<u16> = "FrameHarbor capture test\0".encode_utf16().collect();
            let h = CreateWindowExW(
                0,
                class.as_ptr(),
                label.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                760,
                480,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!h.is_null());
            let source = Source {
                title: "test".into(),
                handle: h as usize,
                pid: std::process::id(),
            };
            let settings = Settings {
                folder: std::env::current_dir()
                    .unwrap()
                    .join("target/smoke")
                    .display()
                    .to_string(),
                fps: 30,
                height: 720,
                quality: 22,
                cursor: false,
                mic: false,
                desktop: false,
                gain: [1., 1.],
            };
            for recording in [false, true] {
                let cap = Session::start(&source, &settings, recording).unwrap();
                let mut msg = std::mem::zeroed();
                let mut seen = false;
                for i in 0..100 {
                    let text: Vec<u16> = format!("FrameHarbor test {i}\0").encode_utf16().collect();
                    if i < 50 {
                        SetWindowTextW(h, text.as_ptr());
                    }
                    use windows_sys::Win32::Graphics::Gdi::*;
                    let dc = GetDC(h);
                    if i < 50 {
                        PatBlt(dc, 0, 0, 640, 360, WHITENESS);
                        PatBlt(dc, i * 8, 50, 40, 40, BLACKNESS);
                    }
                    ReleaseDC(h, dc);
                    while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    if let Some(frame) = cap.frame.lock().unwrap().take() {
                        seen |= frame.iter().any(|b| *b > 80)
                    }
                    thread::sleep(std::time::Duration::from_millis(40));
                }
                println!("seen {seen}");
                let job = cap.finish();
                while !job.is_finished() {
                    while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    thread::sleep(std::time::Duration::from_millis(40));
                }
                let result = job.join().unwrap();

                println!("{}", result.unwrap());
                assert!(seen, "No visible pixels in preview");
            }
            DestroyWindow(h);
        }
    }
}
