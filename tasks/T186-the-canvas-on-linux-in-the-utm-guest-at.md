---
id: T186
title: The canvas on Linux in the UTM guest, at today's main, for the owner to try
status: in-progress
owner: linux vm agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:52Z
---

## Goal

The owner, 2026-12-18: "Also, can we do a deploy in UTM soon? I want to make sure the linux feel is right too." A Linux guest in UTM on the owner's Mac has run the canvas since 2026-12-15 (kit/apps/canvas/dev/open: it starts the VM, copies kit/ into the guest, builds what is stale there, starts a compositor on the VM's display with the canvas full screen, and keeps copying edits). Its scripts have not been touched since that day, while the renderer's pin, the toolchain and the canvas have all moved. Wanted: today's main running there again, for the owner to try, with what can and cannot be judged in a VM said plainly.

## Done when

- [ ] kit/apps/canvas/dev/open brings up today's main in the Linux guest from a clean state and its health request is clean; what had to be fixed is fixed in the scripts; the guest's build goes through the shared build lock
- [ ] Measured in the guest: frame times and input delay with each painter that works there (software, OpenGL, Vulkan if the proposed patch still applies), and the one to use by default for judging feel, with the numbers
- [ ] A short page for the owner: how to open and stop it, what is the same as on real Linux hardware and what is not (the trackpad arrives as a mouse wheel in whole steps, no pinch, the graphics path), and what would be needed to judge the rest
- [ ] The Prototypes pages (Files, Messages, Tasks, the desktop, the window animations) looked at in the guest by the coordinator through the canvas's own pictures before the owner is told it is ready

## Log

- 2026-12-18T09:47Z started
- 2026-12-18T09:48Z Read the scripts and docs. The VM is stopped; UTM 5.0.9. Guest is configured with 12 GiB and 6 cores; the renderer's main crate is measured at about 14 GB, so memory is the first thing to check once it boots.
- 2026-12-18T09:48Z First break: the VM would not start ('the file couldn't be opened because it doesn't exist'). The VM's shared folder still pointed at the checkout's old location (the repository moved since 2026-12-15). Re-pointed it at the main checkout with the same UTM scripting call create uses; nothing else in the VM's configuration changed.
- 2026-12-18T09:52Z UTM also still had the VM's bundle at the checkout's old place: quitting and reopening UTM (no VM was running) made it find the bundle again. The VM now boots with its window minimized through UTM's scripting interface (utmctl start --hide still fails, -10004), and keeps running minimized. Guest: 11.4 GiB usable memory plus 8 GiB of compressed swap (zram), 6 cores, 55 GB free. Scripts changed so far: the guest's build of the renderer takes a shared build slot and the renderer's lock (held from an OrbStack machine, the Mac has no flock), and open checks UTM's paths and has a --no-window WxH mode for agents.
