# Proposed: a layer surface or nothing (T242)

- **What**: a new value of `WaylandSurface`, `LayerOnly`, chosen with `OverlaySpec::wayland`. It
  is a layer-shell surface as `Layer` is, except that it never falls back: where the compositor
  offers no layer-shell to this client, and off Wayland (macOS, Windows, X11), the overlay fails
  with `Availability::Unavailable` and a reason in `OverlayHandle::failure`, as a session-lock
  surface already does, instead of becoming an XWayland window, a toplevel or a macOS panel. Three
  places in `crates/rune/src/overlay/lifetime.rs` (the off-Wayland check and the fallback branch of
  `prepare`, and the Windows CPU path of `show` that must not take it), the variant and its
  documentation in `overlay/options.rs` and `overlay/configured.rs`, and a changelog fragment.
  `Layer`, the default, is unchanged; the enum is `#[non_exhaustive]` and every existing use
  compares with `SessionLock`, so nothing else changes.
- **Why**: the desktop's own pieces (`ShellSurface`, kit/docs/shell-surfaces.md) must never be shown
  as an ordinary window: a wallpaper in a window is a wrong picture, not a degraded one. The
  framework exits 69 with a reason when it gets this failure.
- **Tested**: applies to the fork's `patched` branch at `ecae9f022a149af592e8c3e94bc44e996630c4ce`
  (checked with `patch --dry-run -p1` against a clone at that commit; the paths are the fork's).
  Type-checked and proved through the framework's checks once it is on the fork: a shell surface
  under our compositor started as an ordinary client (no layer-shell offered) exits 69 with the
  reason; under sway (layer-shell offered) it is shown. The renderer's own tests are not run.
