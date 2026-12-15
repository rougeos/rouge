# Scripts

Everything runs from relative paths and keeps its toolchain, crates, caches, build output and
databases under the main checkout's gitignored `build/macos-rune/` (see `env.sh`). Nothing is
installed on the Mac; the first launch downloads Rust 1.99.1 and the crates into that folder and
builds (about 10 minutes).

## Try it

From `desktop/macos-rune-spike/`:

| Command | What opens |
|---|---|
| `dev/run.sh` | The demo with Rune-drawn fields; the Text and Controls tabs also show the AppKit twins |
| `dev/run.sh native` | Task list with its new-task, title and notes fields hosted as real AppKit fields |
| `dev/run.sh rune` | No AppKit views at all: Rune's own fields and controls only |
| `dev/run.sh controls` | The Controls tab: NSSwitch, NSSlider, NSButton, NSPopUpButton beside Rune's, plus the transform, fade, popover and blur probes |
| `dev/run.sh many 200` | 200 hosted AppKit fields on one screen (`DEMO_MANY_RUNE=1` for Rune's) |
| `dev/run.sh a11y` | Self-test: accessibility dumps of every screen and the in-process actions, to `results/selftest/` (window opens without focus, quits itself) |
| `dev/run.sh a11y-external` | The running demo's tree read from outside through the AX API, as VoiceOver does (needs Accessibility permission for the terminal) |
| `dev/run.sh react` | The React and Tailwind demo, production bundle, on Node (`dev/run.sh react bun` for Bun) |
| `dev/run.sh react-dev` | The React demo in Vite dev mode with Fast Refresh |
| `dev/run.sh scroll-rune` | 1,000-row list and a nested list, Rune as shipped |
| `dev/run.sh scroll-bounce` | The same with Rune's own rubber-band and momentum |
| `dev/run.sh scroll-appkit` | The same content in a plain AppKit scroll view (the reference feel) |

The window's database is `build/macos-rune/run/demo.db`; delete it to start fresh.

## The others

- `build.sh [packages]`: release build of the workspace with the pinned toolchain.
- `measure.sh MODE [--size WxH] [--runs N]`: memory, instances, startup, idle, rows, anim,
  anim-noblur, spring, scroll, fields; appends to `results/measure.jsonl`. The frame modes need
  the window on the visible Space.
- `selftest.sh`, `ax-external.sh`, `pump.py`: the accessibility self-test, the external dump, and
  the helper that asks Rune for offscreen frames when the window is covered.
- `scroll-trace.sh`, `scroll_trace.py`, `plot_trace.py`: the synthetic scroll gesture through
  Rune's inspect socket and its plot.
- `ts-run.sh`, `ts_probe.py`: the earlier TypeScript prototype (`ts/app.ts` driving `tshost`)
  under Node and Bun.
- `axnotify/`: `axnotify.m` logs accessibility notifications; `axdumpinject.m` dumps a process's
  accessibility tree in-process (used for the React demo).
- `swift/`: `ax-trusted.swift` (reads whether the terminal is trusted, never prompts) and
  `axdump-external.swift`.
- `../react/`: setup, checks, accessibility dump and dev-mode check for the React demo.
