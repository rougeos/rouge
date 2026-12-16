# Patches we carry on Rune

Rune is the renderer behind `crates/backend-rune` (specs/13-app-framework.md, section 10). Its
source is never committed here. `kit/Cargo.toml` pins it by commit from our own fork,
`rougeos/rune`, branch `patched`: upstream at a chosen commit, plus one commit per patch below.
We make no requests to Rune's maintainers for now (D67).

This folder is the record of what each patch is for: one note per patch.

## Moving to a newer upstream

1. In a clone of the fork: fetch upstream, rebase `patched` onto the chosen upstream commit,
   fix any patch that no longer applies, and push the branch (a rebase needs a forced push of
   that branch; keep the old tip under a dated tag first, so older pins of ours still resolve).
2. In `kit/Cargo.toml`: put the new tip's revision on the seven lines that name the renderer,
   and run `cargo update -p rune`.
3. Build, and run the unit tests and the conformance suite.

Upstream base today: `2276b3dec29c5a7b4e03c38ee813e25e446d3348`.

## The patches

### Linux: the event loop off the main thread

- **What**: on Linux, when `RUNE_ANY_THREAD` is set, Rune builds its event loop with winit's
  `with_any_thread(true)`, so the loop may run on a thread other than the process's main
  thread. Seven lines in `crates/rune/src/window/event_loop.rs`, behind
  `#[cfg(target_os = "linux")]`.
- **Why**: the single-context variant (specs/13-app-framework.md, section 4): the app's
  JavaScript runs on Node's main thread and the drawing loop on a thread of the native
  module's own, so a process has one JavaScript context instead of two. The proof measured it
  at about 10 MB less memory per app and a faster start (its `opt/README.md`). Wayland and X11
  allow an event loop off the main thread; macOS does not, so there the two-context model is the
  only one.
- **Who uses it**: `kit-backend-rune`'s `run_detached` sets the variable; `kit-react start
  --single` asks for it. Against an unpatched Rune, the renderer refuses to start and the launcher
  reports that the native module needs the patched renderer.
- **Upstream**: a small, opt-in change; a candidate to offer upstream when we contribute.
