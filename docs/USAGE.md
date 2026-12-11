# Usage and troubleshooting

## Controls

1. With two displays, first launch selects the non-primary display. With more displays, select a source from **Display**. With only one display, connect another.
2. Use **View** for Always on Top, Fit/Stretch, Maximize/Restore, Full Screen, and Frameless. Fit preserves proportions with black bars; Stretch fills the window.
3. Use **Pause/Play** to freeze the last available frame or resume. Minimizing suspends live capture; restoring resumes unless manually paused.
4. Press **F11** to toggle fullscreen; **Esc** exits it. In frameless mode, left-drag to move, drag edges to resize, and right-click the image or black bars for all actions, including Show Window Frame.
5. Choose a language from **Language**: English, Simplified Chinese, Traditional Chinese, Japanese, Korean, or Russian. Changes apply immediately and the selection is saved.

## Behavior and limitations

- Keep the preview off the source display: overlap pauses capture to avoid recursive mirroring. If the selected source disconnects, the window stays open and resumes when that source returns. Manual Pause remains in effect until Play.
- The preview cannot control the mirrored content. Protected content or exclusive fullscreen applications may appear black; try windowed or borderless mode.
- Presentation is capped at 30 fps; the Windows capture API may deliver frames more frequently. No latency, FPS, CPU, GPU, or memory guarantee is made.

## Troubleshooting and feedback

For a black or stopped preview, check the selected source, Pause state, overlap, and any status/error code in the title or context menu. Report problems in [Issues](https://github.com/shrill3713/DisplayPIP/issues) with the app version, Windows version, CPU architecture, display arrangement/scaling, reproduction steps, and error code. Do not include private screen content.

