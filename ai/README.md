# Customize ReelWink with your own coding assistant

Use any coding assistant that can read text files, including a local model. These guides are development resources. ReelWink runs without an AI service, model download or API key.

## First change

1. Clone the project and create a branch with `git switch -c customize/my-change`.
2. Open the repository root in your editor. Give your assistant [AGENTS.md](../AGENTS.md), [architecture](ARCHITECTURE.md), [design](DESIGN.md) and the relevant Rust files. For a chat-only model, paste the relevant sections and request a unified diff. Leave out personal recordings, credentials and the installer.
3. Pick a prompt below, replace bracketed text and ask for a plan. Review the proposed files and privacy impact before applying code.
4. Run the checks below, inspect `git diff` and commit the changes you want to keep.

Try this first with the [presentation preset example](examples/presentation-preset.md).

| Goal | Prompt |
| --- | --- |
| Extend the recorder | [Add a feature](prompts/add-feature.md) |
| Reproduce and fix a problem | [Fix a bug](prompts/fix-bug.md) |
| Change the appearance | [Customize the interface](prompts/customize-ui.md) |
| Measure CPU and latency | [Optimize performance](prompts/optimize-performance.md) |

## Verification

Follow [Build from source](../README.md#build-from-source) to set up Windows and define `$ff`. Start with these commands from the repository root.

```powershell
cargo fmt --check
cargo test --locked --release --target x86_64-pc-windows-gnu
git diff --check
```

For media changes run `.\smoke.ps1 -FFmpegRoot $ff` for synthetic video and tones. Then run the [window test](../README.md#live-capture-regression-test) in an interactive Windows session. It checks preview and recording with generated motion and a still frame. It does not prove compatibility with Teams or real audio devices.

For UI changes, run the packaged app from dist. Check the minimum window size, keyboard navigation, disabled controls and readable error messages. Use a disposable test window and disable microphone and desktop audio.

See [future ideas](ROADMAP.md) and [contribution guidelines](../CONTRIBUTING.md).
