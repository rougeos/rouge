---
id: T3238
title: Compositor: Cmd+Q falls back to graceful SIGTERM for apps that don't handle it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:33Z
---

## Goal

Ensure Command+Q always quits the focused app gracefully even when the app does not bind Ctrl+Q / Cmd+Q itself, sending a normal termination signal (SIGTERM, never SIGKILL) rather than doing nothing.

The owner, 2027-01-02: "Other feedback: on apps that don't handle it themselves, I want CMD+Q to always work as a normal kill signal (not force kill)."

Today:
- For our own Kit apps (T3083) and third-party apps that bind Ctrl+Q, Cmd+Q (translated to Ctrl+Q for translated apps) triggers the app's own Quit handler.
- For third-party apps that do not handle Ctrl+Q (e.g. egui/SDL/custom-toolkit apps or apps with non-standard quit shortcuts), pressing Cmd+Q currently does nothing.

Requirements:
- Keep forwarding Cmd+Q (or translated Ctrl+Q for translated apps) to the focused app first so apps that handle Quit themselves — including showing an 'Unsaved changes?' confirmation dialog — keep their native behavior.
- If the app does not handle it (does not exit, close a window, open a confirmation dialog/toplevel, or acknowledge Quit via app-menus within a short grace window, e.g. ~200-300 ms), fall back cleanly to sending a normal termination signal (SIGTERM — and/or xdg_toplevel close where appropriate, strictly NEVER escalating to SIGKILL; Force Quit stays explicit).
- Cover both single-process and Flatpak sandboxed apps cleanly (signaling the app's process cleanly via the existing peer pidfd / Flatpak mechanism without breaking other apps or shell surfaces).
- Do not conflict with Control+Command+Q (Lock Screen), Command+Tab switcher's Q, or our own shell surfaces (bar, dock, launcher, lock screen).
- Verify with real/test apps that: (1) an app handling Cmd+Q/Ctrl+Q (including opening a Save dialog) is untouched by the fallback, and (2) an app that ignores Ctrl+Q receives SIGTERM cleanly on Cmd+Q and never receives SIGKILL.

## Done when

- [ ] Pressing Cmd+Q on an app that does not handle Ctrl+Q/Cmd+Q falls back cleanly to sending SIGTERM (never SIGKILL)
- [ ] Apps that handle Cmd+Q/Ctrl+Q themselves (including closing or opening an unsaved-changes dialog) are never interrupted by the fallback
- [ ] Works for both native and Flatpak sandboxed apps without affecting shell surfaces, Lock (Ctrl+Cmd+Q), or Cmd+Tab Q
- [ ] Automated compositor tests pass on both x86_64 and aarch64

## Log

- 2027-01-02T10:33Z To settle before it is built (the coordinator, on reading it): what happens to unsaved work.
  - A busy app may need longer than 300 ms to open its question about unsaved changes. Ended then, it loses the work it was about to ask about.
  - An app that does not know the key may have unsaved work too, and an ending signal gives most apps no chance to ask.
  - A softer first step to try: ask the app's windows to close, as their close button does, since that brings up the app's own question. The signal only if nothing comes of that and no window is left, or after a longer wait while the app still answers.
- 2027-01-02T10:33Z Settled with the lead, 2027-01-02: the 200-300 ms were not the owner's words. The order is:
  - the key goes to the app first, as today
  - then its windows are asked to close, as their close button does, so that an app with unsaved work still asks
  - the normal ending signal when its windows are gone and it still runs, or when nothing came of it after a safe wait; not while a question of the app's stands. Never a forced end.
