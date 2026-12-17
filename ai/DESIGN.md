# Interface conventions

Use the shared colors and theme in src/ui.rs. Mint marks the primary action and selected controls. Coral signals recording and stop. Always include a text or shape cue alongside color.

Keep the source title and preview together. Leave Start and Stop visible at 860 × 600. Allow settings to scroll. Check long window titles, narrow layouts, and both light and dark captured content.

A crossed eye hides the preview. It must never mute audio or end a recording. Keep the elapsed timer and recording label visible while the picture is hidden.

The winking camera is drawn by icon.ps1. Run it in PowerShell on Windows to regenerate the PNG and multi-size ICO. Inspect the 16 px silhouette and rebuild the executable after icon edits.
