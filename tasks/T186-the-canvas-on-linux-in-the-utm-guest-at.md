---
id: T186
title: The canvas on Linux in the UTM guest, at today's main, for the owner to try
status: queued
owner: linux vm agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:46Z
---

## Goal

The owner, 2026-12-18: "Also, can we do a deploy in UTM soon? I want to make sure the linux feel is right too." A Linux guest in UTM on the owner's Mac has run the canvas since 2026-12-15 (kit/apps/canvas/dev/open: it starts the VM, copies kit/ into the guest, builds what is stale there, starts a compositor on the VM's display with the canvas full screen, and keeps copying edits). Its scripts have not been touched since that day, while the renderer's pin, the toolchain and the canvas have all moved. Wanted: today's main running there again, for the owner to try, with what can and cannot be judged in a VM said plainly.

## Done when

- [ ] kit/apps/canvas/dev/open brings up today's main in the Linux guest from a clean state and its health request is clean; what had to be fixed is fixed in the scripts; the guest's build goes through the shared build lock
- [ ] Measured in the guest: frame times and input delay with each painter that works there (software, OpenGL, Vulkan if the proposed patch still applies), and the one to use by default for judging feel, with the numbers
- [ ] A short page for the owner: how to open and stop it, what is the same as on real Linux hardware and what is not (the trackpad arrives as a mouse wheel in whole steps, no pinch, the graphics path), and what would be needed to judge the rest
- [ ] The Prototypes pages (Files, Messages, Tasks, the desktop, the window animations) looked at in the guest by the coordinator through the canvas's own pictures before the owner is told it is ready
