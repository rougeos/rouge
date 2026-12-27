# `surface-late-frame.patch`: a frame pushed as a window finishes drawing is drawn

- **What**: after a window records what it has shown, it looks once more whether a native surface has a newer frame; if so the record is dropped. Five lines in `rune-host/src/window/host/draw/settle.rs`, the repair proposed in upstream's report #12056.
- **Why**: a frame pushed between that look and the record was taken for shown, and stayed off the screen until the next push. A video that pauses there shows the older picture.
- **Check**: `surface-late-frame.check.rs`, a program that pushes 3,000 pairs of frames and counts the second ones never drawn. It runs on a headless `sway`, not in the framework's suite: the fault is a race in the window host, which no test of ours reaches. On a hosted arm64 runner (`gh-52059141691`, pin `pin-2026-12-26v`), three runs each: 30, 27 and 13 lost without the patch, none with it.
- **Not tried**: macOS. Android's host looks and records in the same order; we do not build it.
- **Upstream**: reported there, with this repair.
