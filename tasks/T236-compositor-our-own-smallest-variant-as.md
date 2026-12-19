---
id: T236
title: Compositor: our own, smallest variant, as the session's compositor unit on the dev image (brick 3)
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-19T03:05Z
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
- 2026-12-19T02:53Z On the dev image (base run 50425448809, own VM): drop-in ExecStart=our binary (stripped 5.7 MB, built on Fedora 44 aarch64, nothing copied beside it), rouge-session start dev -> unit active, WAYLAND_DISPLAY=wayland-1 in dev's manager, READY at 583 ms, first frame queued 698 ms, first flip 702 ms; renderer chosen: OpenGL ES on llvmpipe (software EGL device on virtio-gpu card0); dmabuf not offered. The canvas (T074 payload, software painter) started as a transient unit of dev with nothing set by hand drew at (0,0) 1280x800; control-socket picture and QEMU screendump identical by eye (build/t236/canvas-control.png, canvas-screen.png).
- 2026-12-19T03:00Z Findings: (1) pixman on the screen failed with GBM (virtio-gpu's plane names no modifiers, GBM allocates implicit, pixman refuses) -> pixman now draws into dumb buffers; works. (2) Measured on the VM, canvas idle and scrolling (120 wheel clicks, 30 ms apart): llvmpipe 0% idle, 12.9% CPU scrolling, 164 MB RSS, draw median 1.75 ms, first frame 115 ms; pixman 0% idle, 2.4% scrolling, 51 MB, 0.28 ms, first frame 3 ms. Default on a software EGL device is now pixman (ROUGE_COMPOSITOR_RENDERER=gles|pixman overrides for tests). (3) kill -9: restarted in 1.3 s in the same logind session, stale wayland-1 socket and lock taken back under the same name; the canvas exits at once with Broken pipe (exit status 0, unit 'success'). (4) A compositor that fails before READY on its first start: the leader ends the session (systemctl start fails), but the user unit keeps restarting in the dead session (two more starts fail: libseat 'Failed to open session: No such device or address') until its start limit. For the base system's coordinator.
- 2026-12-19T03:03Z Pushed kit/t236 (c97de06f, 4bc28ca0; both carry SSH signatures). Clean stop on pixman: rouge-session stop dev -> compositor unit inactive (dead), result success, exit 0; wayland-1, its lock and the control socket removed; WAYLAND_DISPLAY gone from the manager; graphical-session.target inactive; left running for dev: pipewire, pipewire-pulse, wireplumber, mpris-proxy and the user manager. Journal on stop: 'signal 15: leaving', 'stopping', then smithay 'Failed to restore previous state: Invalid argument' (the CRTC restore on drop, harmless in the VM). Window move by a client's request (canvas title bar drag) works: 0,0 -> 200,200 -> 350,300; resize not tested, the canvas never sends a resize request. A canvas popup menu opens and closes on an outside click. Headless check passes both renderers. VM stopped. Report going to the coordinator.
- 2026-12-19T03:05Z Coordinator's review of the first stage (kit/t236 at 4bc28ca0): read the screen and control pictures (the canvas drawn as a window on the image under the session, text typed into its filter), the stop log (inactive after a stop, exit 0, sockets gone) and the control socket's code. Five changes asked before landing: the control socket off unless a flag asks for it (as built any process of the user could take a picture of the screen silently); no file written at a requester's word; a reader that does not read must not stop the event loop; leave cleanly when the session goes; a small workflow so the crate is checked on main. The base system's coordinator is told about the workflow and given four more points for the session contract.
