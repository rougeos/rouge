# Patches we carry on Rune

Rune is the renderer behind `crates/backend-rune` (specs/13-app-framework.md, section 10). It
is a git dependency pinned by commit in `kit/Cargo.toml`; its source is never committed here.

This folder is the record of what each patch is for: one note per patch, below. The patches
are to be carried as commits on a branch of our own fork of Rune, rebased on upstream from time
to time; that branch will be their source of truth. Until it exists, the patch files here are
applied to a local checkout by `apply.sh`. When it exists: point `kit/Cargo.toml` at the fork
(one URL and one revision, see the comment there), delete the `.patch` files and `apply.sh`,
and keep the notes.

## How a build uses them

- **Without the patches** (the default, and what a fresh clone builds): Cargo fetches Rune at
  the pinned commit from git. Everything builds and runs; only what a patch adds is missing.
- **With the patches**: `patches/rune/apply.sh` makes a checkout of the pinned commit in
  `kit/.rune/rune`, applies every patch here with `git apply`, and writes
  `kit/.cargo/config.toml` with a `[patch."https://github.com/anomalyco/rune"]` entry that
  points the `rune` crate at that checkout. Both folders are gitignored. `apply.sh off` removes
  the redirection; `apply.sh status` says which one is in force.

Rune's other crates (`rune-text`, `rune-render` and the rest) come along with `rune` as path
dependencies of the checkout, so only `rune` needs the entry. The `[patch.crates-io]` block in
`kit/Cargo.toml` (wgpu, wgpu-hal, naga, winit, sctk-adwaita, parley_engine, from Rune's
repository at the same commit) is Rune's own requirement for its forks and stays in both modes.

While the redirection is on, Cargo rewrites `Cargo.lock` to record Rune's crates as local
paths. Do not commit that state: `apply.sh` keeps a copy of the committed lock file and
`apply.sh off` restores it.

The checkout sits inside `kit/` but is excluded from our Cargo workspace (`exclude` in
`kit/Cargo.toml`); without that, Cargo would treat it as a member and resolve its
`workspace = true` dependencies against our workspace instead of Rune's.

To move the pin or the source: change the URL or revision on the seven lines of the
renderer's block in `kit/Cargo.toml` (all the same), run `cargo update -p rune`, rerun
`apply.sh` and fix any patch that no longer applies.

## The patches

### 0001-linux-event-loop-off-main-thread.patch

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
  --single` asks for it. Without the patch, Rune refuses to start and the launcher reports
  that the native module needs the patched renderer.
- **Upstream**: a small, opt-in change; a candidate to offer upstream when we contribute.
