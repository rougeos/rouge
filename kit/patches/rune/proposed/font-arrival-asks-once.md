# `font-arrival-asks-once.patch`: a face that arrives asks for one frame

- **What**: a runtime whose text is behind asks for a frame once for each change of the fonts, not at every turn of the loop. In `rune-runtime`, `font_families.rs` and `commit.rs`; the repair proposed in upstream's report #12008.
- **Why**: a covered window commits nothing, so it asked again at every turn: one processor at full load on macOS until the window was uncovered.
- **Check**: `font-arrival-asks-once.check.patch`, a test for `kit/crates/backend-rune` that lands with the pin that carries the patch (it fails without it). Seen on the build machine on `pin-2026-12-26v`: "it asked again" without the patch, passes with it.
- **Not tried**: a covered window on macOS itself; the check calls the runtime.
- **Upstream**: reported there, with this repair.
