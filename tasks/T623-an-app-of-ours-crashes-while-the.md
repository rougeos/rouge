---
id: T623
title: An app of ours crashes while the compositor goes away under it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T05:35Z
---

## Goal

Seen on the laptop's trial by the Mac coordinator, 2026-12-23: when the compositor was restarted, an app of ours (Tasks) ended with a segmentation fault while its connection to the compositor was being torn down. The trace ends in the Wayland client library destroying an object (wl_proxy_destroy, called from our native module) after the connection was gone.

The pieces of the shell and both apps came back in under 600 ms, so nothing was lost that time; but an app that crashes instead of ending is a core dump at every restart of the compositor, and it is in the way of an app surviving one (T574).

The owner's rule (D86): a single app should never be able to crash the desktop; the reverse holds for our own code too.

## Done when

- [ ] Reproduced without the laptop: the compositor ended under a running app of ours, on both painters, 20 times; the fault or its absence counted
- [ ] The cause named (which object is destroyed after the disconnect, ours or the renderer's) and fixed where it is; if in the renderer, as a patch on the fork
- [ ] A check: the compositor ends under an app, the app ends with a clean status and no core, 20 of 20
