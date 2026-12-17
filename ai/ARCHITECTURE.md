# Architecture

| Change | Begin here | Check next |
| --- | --- | --- |
| Source listing | src/source.rs | src/ui.rs filtering and selected handle |
| Preview and recording transitions | src/main.rs | src/session.rs and src/ui.rs |
| Global keys | src/keys.rs | src/main.rs command dispatch |
| Audio | src/audio.rs | src/session.rs final mix |
| Packaging | package.ps1 | build.rs, assets/icon.rc and icon.ps1 |

## Follow one recording

Selection starts a silent preview when the eye is enabled. The Win32 handle identifies the source even if the title changes. FFmpeg runs next to the executable and captures using gfxcapture. The renderer consumes RGB frames. Match the dimensions in SIZE and the FFmpeg graph whenever the preview format changes.

Starting from preview queues recording until preview shutdown completes. A timed worker feeds the latest YUV frame to the encoder, repeating still slides. Preview visibility controls display independently of the recording clock.

WASAPI inputs write PCM tracks. The audio writer pads silent intervals. Stop closes streams on their owning thread, then a background job combines the tracks with H.264 video. Success removes intermediates. If conversion fails, preserve the source files and surface the error.

## Local files

Recordings default to `%USERPROFILE%\Videos\ReelWink`. Global key choices live in `%LOCALAPPDATA%\ReelWink\shortcuts.txt`. The two comma-separated values map to record and preview. Zero disables a key. F1 through F11 map to 1 through 11.
