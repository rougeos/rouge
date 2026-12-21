---
id: T186
title: The canvas on Linux in the UTM guest, at today's main, for the owner to try
status: done
owner: linux vm agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "Also, can we do a deploy in UTM soon? I want to make sure the linux feel is right too."

A Linux guest in UTM on the owner's Mac has run the canvas since 2026-12-15 (kit/apps/canvas/dev/open: it starts the VM, copies kit/ into the guest, builds what is stale there, starts a compositor on the VM's display with the canvas full screen, and keeps copying edits).

Its scripts have not been touched since that day, while the renderer's pin, the toolchain and the canvas have all moved.

Wanted: today's main running there again, for the owner to try, with what can and cannot be judged in a VM said plainly.

## Done when

- [x] kit/apps/canvas/dev/open brings up today's main in the Linux guest from a clean state and its health request is clean; what had to be fixed is fixed in the scripts;
  - the guest's build goes through the shared build lock
- [x] Measured in the guest: frame times and input delay with each painter that works there (software, OpenGL, Vulkan if the proposed patch still applies), and the one to use by default for judging feel, with the numbers
- [x] A short page for the owner: how to open and stop it, what is the same as on real Linux hardware and what is not (the trackpad arrives as a mouse wheel in whole steps, no pinch, the graphics path), and what would be needed to judge the rest
- [ ] The Prototypes pages (Files, Messages, Tasks, the desktop, the window animations) looked at in the guest by the coordinator through the canvas's own pictures before the owner is told it is ready

## Log

- 2026-12-18T09:47Z started
- 2026-12-18T09:48Z Read the scripts and docs. The VM is stopped; UTM 5.0.9.
  - Guest is configured with 12 GiB and 6 cores; the renderer's main crate is measured at about 14 GB, so memory is the first thing to check once it boots.
- 2026-12-18T09:48Z First break: the VM would not start ('the file couldn't be opened because it doesn't exist').
  - The VM's shared folder still pointed at the checkout's old location (the repository moved since 2026-12-15).
  - Re-pointed it at the main checkout with the same UTM scripting call create uses; nothing else in the VM's configuration changed.
- 2026-12-18T09:52Z UTM also still had the VM's bundle at the checkout's old place: quitting and reopening UTM (no VM was running) made it find the bundle again.
  - The VM now boots with its window minimized through UTM's scripting interface (utmctl start --hide still fails, -10004), and keeps running minimized.
  - Guest: 11.4 GiB usable memory plus 8 GiB of compressed swap (zram), 6 cores, 55 GB free.
  - Scripts changed so far: the guest's build of the renderer takes a shared build slot and the renderer's lock (held from an OrbStack machine, the Mac has no flock), and open checks UTM's paths and has a --no-window WxH mode for agents.
- 2026-12-18T09:58Z open from a clean guest copy (kit/ deleted in the guest, target included) works at today's main: 309 s in all;
  - the native module with the renderer built in the guest in 4 min 51 s, through a shared build slot and the renderer's lock (slot taken after 1 s, held 303 s).
  - Peak memory in the guest while building: 6.9 of 11.6 GiB, no swap used, so the guest builds it comfortably (the 14 GB figure is the build machine's, not this build's).
  - Health: 158 entries from 35 files, every file loaded. First frame 692 ms after launch (CPU painter).
- 2026-12-18T10:02Z Measuring in the guest with input written into the QEMU tablet's own input device (the path UTM's pointer and wheel take: kernel, libinput, sway, the canvas), display 5120x2820 at scale 2, UTM's window minimized.
  - First finding: a custom display mode without a rate runs sway at '0 Hz' and frames come about 10% slower (53 against 56 to 58 a second while scrolling); the scripts now ask for 60 Hz.
  - CPU painter: scrolling the 10,000-row table 56 fps, 5.6 ms a frame, 0.35 of a core, a wheel click to the first frame that moved 37 ms median;
  - but anything with a blurred material is unusable: dragging a window on the materials desktop 2 fps, 370 to 500 ms a frame on 5 cores, about 0.9 s from input to frame;
  - the window opening animation 7 fps, 50 to 325 ms a frame.
- 2026-12-18T10:24Z Measured each painter in the guest (5120x2820 at scale 2, 60 Hz; input through the QEMU tablet's device). OpenGL: scrolling 57 to 59 fps, a wheel click to the frame that moved 26 ms median;
  - dragging a window on the materials desktop 59.6 fps, the window drawn 14 ms after the input arrived; the opening animation's frames 16.6 ms apart (median);
  - first frame 5.7 to 7.7 s after launch. CPU: scrolling 47 to 56 fps, click to frame 32 to 37 ms; materials 1 to 4 fps (370 to 1200 ms a frame on 5 cores); first frame 2.5 to 3 s.
  - Vulkan needs the proposed patch still (unpatched, the canvas dies at the first frame with the same MoltenVK shader error);
  - with it built in the guest only (a separate target folder, not on the fork): scrolling 58 fps, click to frame 24 ms, the material drag 23 fps (window drawn 33 ms after input), the animation 21 ms a frame.
  - Pictures: CPU and Vulkan match the build machines' pictures to the pixel (apart from source changes since that run: the folder and share icons);
  - OpenGL draws every backdrop blur as plain translucency (the renderer warns: the GL surface has no copy usage, so the backdrop copy is skipped) and cannot take the canvas's own shot (no pixel readback), so pictures came from grim in the guest.
  - Default painter in open is now gl: the only one fast enough on every page; its missing blur is the price.
- 2026-12-18T10:26Z Pushed kit/t186 (1d989e33): the scripts (UTM path check, the guest build through the shared lock with its time and memory, 60 Hz, --no-window for agents, the owner's window bounds kept, OpenGL by default) and kit/docs/linux-vm.md with its row in docs/README.md.
  - Verified end to end from a stopped VM: open --no-window brought today's main up in 42 s with health clean (158 entries, every file loaded), a saved file reached the guest in 32 ms and its frame 344 ms after the save, stop stopped the canvas and the VM.
  - Not verified: the owner's path with UTM's window shown (the display following the window, the minimized window brought back), which needs the window on the screen. VM left stopped.
- 2026-12-18T10:43Z Workflow run 50275998899 on kit/t186 (1d989e33) passed on arm64 (build, unit and pictures, conformance, both behaviour shards).
  - Done on my side; for the coordinator: the guest pages still need your look before the owner is told (done-when item 4), and the owner's path with UTM's window shown is untested.
- 2026-12-18T10:43Z checked: kit/apps/canvas/dev/open brings up today's main in the Linux guest from a clean state and its health request is clean; what had to be fixed is fixed in the scripts;
  - the guest's build goes through the shared build lock
- 2026-12-18T10:43Z checked: Measured in the guest: frame times and input delay with each painter that works there (software, OpenGL, Vulkan if the proposed patch still applies), and the one to use by default for judging feel, with the numbers
- 2026-12-18T10:43Z checked: A short page for the owner: how to open and stop it, what is the same as on real Linux hardware and what is not (the trackpad arrives as a mouse wheel in whole steps, no pinch, the graphics path), and what would be needed to judge the rest
- 2026-12-18T10:45Z Landed on main as a86a804a (run 50275998899 read: arm64 green; scripts and a doc only).
  - The guest's pictures read by the coordinator (the OpenGL painter, taken inside the guest): the materials desktop in light, with Files and Messages on the material and no blur behind them, as the doc says;
  - the Tasks page in dark: text, icons, corners and panels as on the Mac. For the owner: kit/apps/canvas/dev/open, about 5 minutes the first time.
  - Reported to the owner as they are: the agent quit and reopened UTM once (no guest was running) and pointed the guest's shared folder at the moved checkout;
  - its runs overwrote the saved window size, which it put back; the older display-wake helper calls caffeinate for one second at each start, written before the rule against it.
- 2026-12-18T11:41Z done

## Result

Landed as the Linux guest scripts and kit/docs/linux-vm.md: the canvas opens in the guest on the OpenGL painter; the guest's pictures read by the coordinator.

The feel is the owner's to judge; real hardware is needed for the trackpad and the blur.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
