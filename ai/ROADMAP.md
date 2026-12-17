# Ideas for future contributions

These ideas are open for discussion.

- **Presentation preset** — apply 720p and 15 fps while preserving audio and folder choices. See the [example](examples/presentation-preset.md).
- **Pause and resume** — account for paused time in both the PCM and video clocks. Measure drift after repeated pauses.
- **Application audio** — select the intended process explicitly and warn if isolation fails. Never substitute system audio silently.
- **Hardware encoding** — compare CPU cost, output quality and fallback behavior on machines with and without supported GPUs.
