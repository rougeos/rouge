---
id: T236
title: Compositor: our own, smallest variant, as the session's compositor unit on the dev image (brick 3)
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-19T02:51Z
---

## Goal

Brick 3 of the desktop part's plan (specs/kit-plan.md): our own compositor, in its smallest variant, running as the one compositor unit of a signed-in user's session on our image (specs/34-session.md), in place of the example compositor the image carries today. The plan is section 4 of kit/docs/on-our-image.md; the earlier proof is spec 02 section 10.1 (branches spike/compositor and spike/compositor-gpu). Everything of the desktop environment that is not an app's window will live in it or beside it, and the pointer path (T106), the action that always returns to the desktop (T107) and window frames (T120) are built on it.

This first stage is the smallest thing worth having: one output, the seat from logind, one window of ours with input, started and stopped by the session's own tool, on the dev image in a VM. Not in this stage: a background scene, layer-shell panels, effects, several outputs, hot-plug, Xwayland, real hardware, the image element (a later stage, with the base system's coordinator).

## Done when

- [ ] A crate of ours in the tree builds a compositor on Smithay at the base system's pin: one output through DRM/KMS, the seat from logind through libseat, input through libinput, drawing with OpenGL ES (a software EGL device allowed on purpose) and pixman as the fallback; it sets WAYLAND_DISPLAY in the user's manager and sends READY=1 as spec 34 asks.
- [ ] On the dev image in a VM, started by 'rouge-session start dev' through a drop-in for rouge-compositor.service, it shows a kit app (the canvas or the Tasks app) as a window, with keyboard and pointer input; killed, it is restarted by its unit; 'rouge-session stop dev' ends it cleanly. Pictures of the output and the unit's log are read by the coordinator.
- [ ] A control socket lists the windows and gives a picture of the output, and a check that needs no screen (a headless run) holds the basics.
- [ ] The list of what the session contract (spec 34) and the early picture's hand-over (spec 35) leave open or get wrong, for the base system's coordinator; and a short doc of how it is built, run and checked.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T02:36Z started
- 2026-12-19T02:37Z Started: branch kit/t236 from origin/main; making own VM (build/mac-vm-comp, port 2292) from base run 50425448809 in the background; reading the proof's compositor code.
- 2026-12-19T02:48Z Crate desktop/compositor compiles on Smithay 82b88fd (udev/DRM + headless, GLES/llvmpipe/pixman, xdg-shell, layer-shell, decoration client-side, viewporter, fractional scale, presentation time, cursor-shape, data device, control socket). Next: headless check and the build for the image.
- 2026-12-19T02:51Z Headless check passes (test/headless-check.py): pixman and GLES on llvmpipe on the build machine; idle draws its first frame then none, window listed and drawn where listed, idle with a window draws none, SIGTERM exits 0 and removes sockets. Commit on kit/t236 (not pushed yet).
