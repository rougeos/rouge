---
id: T299
title: A first dev image to play with windows: our compositor, our frames, a few of our apps
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T05:33Z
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
