<img src="assets/reelwink.png" alt="Winking camera" width="88">

# ReelWink

*One eye on your screen. Both hands on your work.*

[Windows installer](ReelWink.msi) · [Customize with AI](ai/README.md) · [Contribute](CONTRIBUTING.md) · [Changes](CHANGELOG.md)

**A native Windows recorder for presentations and multitasking.** Choose a meeting window, check the preview, and keep working in other apps. ReelWink uses Rust, egui, Windows Graphics Capture, WASAPI and a local FFmpeg process. It saves MP4 files locally.

> [!NOTE]
> **ReelWink is still experimental.** More updates, bug fixes, and improvements are coming soon.
>
> Found a bug or have an idea for a new feature? Open an issue in this repository. Suggestions about the app, documentation, and setup are all welcome!

## Get started

On 64-bit Windows 11, double-click **ReelWink.msi** in the repository root. The unsigned installer creates desktop and Start menu shortcuts for your account. No separate FFmpeg install is needed. Remove it through Windows Settings → Apps → Installed apps. Uninstall this version before installing another local build of 0.1.0.

1. Open the meeting in its own restored window. Choose **Windows**, search for the meeting title, and select the meeting. Use **Refresh** if it just opened. **Displays** captures everything visible on a monitor.
2. Preview starts on selection. Click the eye to hide or show it. Click the picture or Expand to enlarge it. Show sources restores the list. Check the picture with the meeting behind another window.
3. Set resolution, frame rate, quality, cursor visibility and audio. For slides, try **720p · 15 fps · Balanced**. Desktop captures **all audio on the default playback device**, including alerts. Match the Teams speaker device to Windows. Microphone capture is optional.
4. Choose a folder and click **Start recording**. Watch the meters. Stop and wait for **Saved** before closing. Play a short test before an important call.

The default location is `%USERPROFILE%\Videos\ReelWink`. Only record with permission. Keep the meeting restored, even when covered. Minimized windows, protected video, remote desktops and GPU drivers may cause frozen or black frames. If needed, try Teams in a separate browser window. The recorder cannot bypass capture protection.

Upgrading from FrameHarbor? ReelWink installs separately and uses its own folders. Close FrameHarbor first so the two programs do not compete for global shortcuts. Your earlier videos remain in their original location.

## Customize with your own AI assistant

Start with the [AI development guide](ai/README.md). It includes a [source map](ai/ARCHITECTURE.md), reusable prompts, and a [worked request for a presentation preset](ai/examples/presentation-preset.md). Open this repository in your coding assistant or share the relevant text files with a local model. See [AGENTS.md](AGENTS.md) for project conventions. No model or API key is needed to use ReelWink.

## Keyboard shortcuts

Open **Settings** to assign F1 through F11 or Off. F10 starts or stops recording the selected source. F9 toggles preview without stopping a recording. These global keys are reserved while ReelWink is running. Choose Off if another app needs them. Close the settings panel before using shortcuts. Bindings are saved in `%LOCALAPPDATA%\ReelWink\shortcuts.txt`. An unavailable key is reported in the header.

The preview uses 1280 × 720 with Lanczos scaling, up to 15 fps before recording and 10 fps during recording. Output resolution and frame rate are independent of the preview.

## Inside the recorder

| Module | Responsibility |
| --- | --- |
| `src/main.rs` | Session lifecycle and preview-to-record transitions |
| `src/ui.rs` | Studio layout, source search, audio meters and recording controls |
| `src/source.rs` | Win32 enumeration and native window or display handles |
| `src/session.rs` | Capture, independent video clock, H.264 encoding and MP4 finalization |
| `src/keys.rs` | Windows global hotkeys and persisted bindings |
| `src/audio.rs` | Default WASAPI loopback and microphone inputs, meters and silence padding |

The capture worker supplies the latest frame. A separate Rust clock repeats it when slides are still. The encoder writes H.264 to an intermediate MKV while audio writers store signed 16-bit PCM beside it. Stop mixes audio to AAC and copies the video into MP4 without another video encode. Leave room for both video files and temporary audio (about 690 MB/hour for each 48 kHz stereo track). If finalization fails, check the output folder for intermediate files and logs. These can contain private material.

**Scope of 0.1.0.** Single-source recording at 720p, 1080p or 1440p and 15, 30 or 60 fps. Actual throughput depends on CPU and GPU. Preview is lower resolution. Settings and gain are selected before recording. This version has no scene composition, webcam overlays, streaming, pause, or per-application audio isolation.

## Build from source

Use PowerShell 7 on Windows x64, Git, Rust stable with the `x86_64-pc-windows-gnu` target, a compatible MinGW linker, and Windows Installer COM and MakeCab. The local build used Rust 1.100.1, LLVM MinGW 20250613 and [Gyan FFmpeg 9.1 essentials](https://www.gyan.dev/ffmpeg/builds/). The FFmpeg build must support gfxcapture with hwnd and hmonitor, libx264 and AAC.

On this development machine the ignored `.tools` folder contains the toolchain. From the repository root run

```powershell
. .\dev.ps1
$ff = (Resolve-Path .\.tools\ffmpeg-9.1-essentials_build).Path
cargo test --locked --release --target x86_64-pc-windows-gnu
.\smoke.ps1 -FFmpegRoot $ff
.\package.ps1 -FFmpegRoot $ff
```

For a fresh clone, install [Rust](https://rustup.rs/) and MinGW-w64 GCC on PATH, run `rustup target add x86_64-pc-windows-gnu`, skip dev.ps1 and set `$ff` to the extracted FFmpeg folder containing bin, LICENSE and README.txt. Alternatively use [LLVM MinGW](https://github.com/mstorsjo/llvm-mingw/releases/tag/20250613) under .tools/mingw64 with project-local Rust under .tools/cargo and .tools/rustup as configured in dev.ps1. Docker is optional and unused.

Packaging produces `dist/ReelWink.msi` and a runnable folder with both executables. Keep ffmpeg.exe beside reelwink.exe. The root MSI is tracked for convenience. Local tools, test recordings under target and dist are ignored.

### Live capture regression test

The smoke script uses generated tones and video. The following separate test opens its own temporary window, draws motion followed by a still image, records only that window with audio disabled and saves a sample under target/smoke.

```powershell
$build = cargo test --release --target x86_64-pc-windows-gnu --no-run --message-format=json |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object { $_.executable -and $_.profile.test } | Select-Object -Last 1
Copy-Item "$ff\bin\ffmpeg.exe" (Split-Path $build.executable) -Force
cargo test --release --target x86_64-pc-windows-gnu own_window -- --ignored --nocapture
```

## Third-party software

FFmpeg runs as a separate executable. The local MSI includes the vendor's GPLv3 license and build details as COPYING.txt and FFmpeg.txt. See the [FFmpeg source revision](https://github.com/FFmpeg/FFmpeg/commit/74e4393595). Before distributing binary installers, review the redistribution and corresponding-source requirements for the exact build and dependencies. The tracked MSI contains FFmpeg. Review the installer and Git history before making this repository public.
