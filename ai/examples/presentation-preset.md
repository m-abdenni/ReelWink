# Example request for a presentation preset

Copy this request into your assistant with the repository open.

> Read AGENTS.md, src/main.rs, src/ui.rs and the Settings struct in src/session.rs. Add a Presentation button to the video panel. Apply 720p, 15 fps and Balanced quality. Preserve the folder, microphone, desktop audio, gains and cursor choice. Disable it while recording or saving. Add a unit test that starts with different settings and confirms only the three video fields change. Show me the diff and verification results.

## Review the result

1. Select 1440p and 60 fps. Change the microphone gain and output folder.
2. Apply Presentation. Verify the summary and selected controls agree and the gain and folder are unchanged.
3. Record a temporary window with audio disabled. Verify the file with ffprobe and confirm the preset stays disabled until saving finishes.

This is a practice task. The preset is not included in the current app.
