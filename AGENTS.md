# Working on ReelWink

Read [the customization guide](ai/README.md) and [architecture](ai/ARCHITECTURE.md) before changing capture behavior. The root README contains Windows build instructions. Some assistants need these files attached explicitly.

- Inspect the current Git diff first. Preserve unrelated work and keep changes focused.
- Use the selected window handle. Never silently switch a failed window capture to a display. Preview must stay silent. Hiding the preview must leave an active recording intact.
- Keep recording and media processing local. Use generated media or the test window for checks. Keep personal recordings, device names, logs and keys out of commits and prompts.
- Preserve recoverable MKV and PCM files if MP4 conversion fails. Keep encoding and expensive file operations off the UI thread.
- Format with `cargo fmt`. Run `cargo test --locked --release --target x86_64-pc-windows-gnu`. See [verification](ai/README.md#verification) for additional checks.
- Report changes, test results and anything untested. Update user documentation for visible changes. Rebuild the tracked MSI only for an intended release. Do not publish changes unless requested.
