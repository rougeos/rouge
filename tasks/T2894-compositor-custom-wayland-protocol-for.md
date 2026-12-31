---
id: T2894
title: Compositor: custom Wayland protocol for compositor-drawn window controls over client titlebars
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T07:45Z
parent: T2535
---

## Goal

Design and implement a minimal custom Wayland protocol allowing a client-side-decorated (CSD) app to keep its own top bar/tabs while reserving space for the compositor to draw and handle Rouge's real window controls (traffic lights) on top, macOS-style.

Owner, 2026-12-30:

Are there wayland protocols that can let us draw the window controls ourselves and not let the app do it?
Ok yes, let's have a task for the custom protocol too.

Scope:
- Define a minimal, clean Wayland protocol extension (advertised by our compositor) where:
  1. The compositor advertises the exact reserved control-box geometry (width, height, corner inset / layout side) so the app knows how much blank space to leave in its titlebar/tabbar.
  2. The client attaches the control-box placement (or acknowledges the reserved inset + enabled controls: close/minimize/maximize/fullscreen) to its xdg_toplevel surface, and suppresses drawing its own window buttons.
  3. The compositor paints Rouge's real accent window controls in that space (handling hover, press, inactive, light/dark, scale, and fullscreen/kiosk hiding) and intercepts pointer hits there before forwarding other events to the client.
- Keep it strictly additive and safe: apps that do not bind the protocol keep working unchanged via xdg-decoration SSD or existing CSD handling.
- Document the protocol cleanly so it can be adopted by Kit apps, our Chromium fork (T2736), and patched Flatport runtimes/toolkits (e.g. GTK/libadwaita, Electron) in follow-up tasks.

## Done when

- [ ] Write the protocol specification and security/input boundary notes (covering hit-testing, resize/fullscreen/kiosk transitions, scale changes, and untrusted-client validation) and review with kit-coordinator (and outside security review if needed).
- [ ] Implement the protocol in desktop/compositor with automated compositor behavior and rendering checks (hover, press, close/minimize/maximize, fullscreen hiding, scale 1x/2x) on both architectures.
- [ ] Verify end-to-end with a real Wayland client reserving space and receiving compositor-drawn Rouge window controls, and document integration guidance for toolkits/browsers.

## Log

- 2026-12-31T07:45Z Placed in Kit's plan after the owner's points from the laptop (T2869, T2881, T2884, T2892).
  - The first piece is the written protocol alone, read by both outside harnesses, since any app can speak it.
  - What it must settle: the compositor draws and takes the presses, so an app can never cover, move or fake the buttons it reserved room for; an app that says it leaves room and does not; an app that hangs still closes (D93, D202).
  - T2535 is the way for Chrome and Firefox as they come, which do not know this protocol. It stays.
