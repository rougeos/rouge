---
id: T299
title: A first dev image to play with windows: our compositor, our frames, a few of our apps
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T05:46Z
---

## Goal

The owner, 2026-12-21: "How are we doing on the compositor? When do you expect that I'll be able to start playing with windows on actual hardware?"

A first dev image the owner can boot and play with: the session starts our compositor, the desktop's background shows, and a few of our apps open as real windows with our window frames (moved, resized, maximized, closed, fullscreen and out of it), started by the session or by one key, with nothing copied in by hand.

What it needs, each its own task:

- the framework's JavaScript side, the launcher and the background piece in the image (T257, stages 3 and 4);
- the real painter as a piece of the shell on the image, so frames have our look, and our apps declaring their shape (T258, T120);
- the fullscreen way out with the three review findings closed (T263), then the compositor's pin in the image moved once;
- a play set: which apps the dev image's session starts (the canvas, the Tasks app over a sample folder, the Files prototype, one app of another toolkit for the server-side frame), and one key that opens another window, since there is no launcher or dock yet;
- a display scale setting for a dense screen (T292), without which everything is half size on a 2x panel.

Then: looked at by the coordinator booted in a VM, before the owner is told; and on hardware by the way the base system's coordinator (an x86_64 machine) and the Apple Silicon coordinator give.

## Done when

- [ ] The dev image boots in a VM into our compositor with the background and the play set's windows, nothing copied by hand; pictures and the log read by the coordinator
- [ ] Windows can be moved, resized, maximized, closed and taken in and out of fullscreen, with our frames
- [ ] The owner is told how to put it on a machine, with what works and what does not
- [ ] The owner has used it

## Log

- 2026-12-21T05:23Z Facts from the two other coordinators, 2026-12-21, as theirs:
  - Base system: an installer (rouge-install, in the dev image, started from a USB stick) is on main since today, seen in VMs and CI, not yet on hardware; the public download (D189) is being built, roughly a day, then one install on the lab machine before it is called ready. Limits: Secure Boot off, a 16 GB stick, no sign-in screen. The session starts the example compositor by default today; the flip to ours is due and the base system's coordinator does it on its side today. The lab machine can be used through the KVM, with the KVM's delay; it follows main's green runs.
  - Apple Silicon: its kernel is live on an M1 MacBook Air with the display, GPU, keyboard and trackpad; missing for our dev image there: its kernel repository published, the Apple variant in an arm64 dev build, and Mesa's driver for that GPU in the image; about one to two days after those, started over a cable with no installer. The panel is 2x: half size at scale 1.
  - So display scale in the compositor (T292) is started now, stage one: a scale per output from the panel's density.
- 2026-12-21T05:33Z The play set, ruled by the coordinator on the image agent's groundwork:
  - the Tasks app over its sample folder and the demo app, one window each at session start; zenity (GTK 3, GTK_CSD=0) for the server-side frame; not the canvas (it runs only in dev mode, which is not on the image); the Files and Messages prototypes as windows of their own follow, as a kit change;
  - no key: the compositor's shortcuts are not designed. Instead a dev-only piece of the shell, a plain strip of labelled buttons that each start another window, named as a development aid and looking like nothing we designed;
  - stage 4 (the background piece) first, right after the image run's verdict.
- 2026-12-21T05:46Z Proposal: the play set on the dev/TEST image (the image agent's; the coordinator's rulings applied). Nothing built yet.
  - What: Tasks over a sample folder and demo, each one window at session start, over the background; zenity (GTK 3, GTK_CSD=0) for the server-side frame; a strip at the bottom edge with one plain button per app, each opening another window. web-demo is left out: no web engine in the image. The canvas is left out (dev mode only).
  - Tasks reads TASKS_DIR = /usr/share/rouge/dev/tasks-sample, a copy of kit/apps/tasks/fixture, read-only; no task tool on the image, so the answer form fails plainly.
  - The strip: a new app, kit/apps/dev-strip (a kit change on a kit/ branch, landed by the coordinator, then pinned): a ShellSurface named dev-strip, level aboveWindows, edge bottom, isSpaceReserved (maximized windows stop above it), keyboard never; a plain Row of the library's Buttons labelled "Tasks", "Demo", "GTK dialog". T242 already gives all of that; nothing is missing there.
  - How a window starts: one dev-only script, /usr/libexec/rouge-dev/rouge-dev-app NAME, which asks the user manager for a transient unit in app.slice (systemd-run --user --slice=app.slice --collect --quiet). It is a transient service, not the scope spec 32 names: a scope would make the app a child of the caller and give it the caller's descriptors and environment. Coming from the strip, that would be the shell's connection. With a service, the user manager forks the app with its own environment (which holds WAYLAND_DISPLAY), so nothing of the strip's reaches it. To be settled with the base system's coordinator: whether a service in app.slice is acceptable for a dev aid, or a scope is required.
  - May a piece start processes? The compositor does not forbid it. It passes a fixed environment (DBUS_SESSION_BUS_ADDRESS and XDG_RUNTIME_DIR among it, so systemd-run reaches the user manager). Its README makes the piece responsible for not handing its connection to a child. So the strip starts only systemd-run, with WAYLAND_SOCKET taken out of its environment. The VM check reads the app's /proc/PID/fd and environment for any trace of the shell's connection.
  - At session start: a dev-only user unit, rouge-dev-apps.service (PartOf, After and WantedBy graphical-session.target, per spec 34 section 3; prefix rouge-), oneshot, runs rouge-dev-app tasks and rouge-dev-app demo. To be asked of the base system's coordinator: whether this unit belongs in the TEST session's files or in our element.
  - Elements: kit/play.bst builds tasks, demo and dev-strip from the same pinned commit as the launcher (the same commit check), and installs /usr/lib/rouge/apps/{tasks,demo,dev-strip}/, the sample folder, the script, the unit, and dev-strip.shell (order 90). os/files/product-absent names kit/play.bst, so the lint fails a product image that carries it.
  - Checked in a VM (a G test, with pictures): after rouge-session start with our compositor, the background, the strip and the two windows are on screen. A press on each button adds a window; zenity's has our server frame. Through the compositor's control socket (--control, dev only), each window is moved, resized, maximized, closed, and taken into and out of fullscreen, with a picture at each step. The strip holds no keyboard, and a maximized window stops above it.
  - Where it meets other work: the TEST session's default flips to our compositor (T301, the base system's): until then the check uses --compositor rouge. The compositor's pin moves to 54089050 (fullscreen), also the base system's: the fullscreen checks need it. The real painter (after kit/t258-shape): until it is in, our apps draw their own frames and zenity gets the stand-in server frame. Display scale (T292): the check runs at scale 1.
  - The Files and Messages prototypes as windows of their own: each needs a main.tsx that renders the prototype's screen with its fakes (they behave over fake data already), a package.json with kit.id, name and hasWindow true, and build and start scripts like Tasks'. Then they are added to kit/play.bst and the strip.
