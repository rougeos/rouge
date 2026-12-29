---
id: T121
title: Multi-monitor: connected monitors do not flash when another is plugged in (D171)
status: in-progress
owner: t121-hotplug
area: kit
created: 2026-12-18
updated: 2026-12-29T10:39Z
---

## Goal

For the longer term, not for now.

The owner, 2026-12-18: "For multi-monitor support, it should be as much as possible like macOS, where the connected monitors don't flash when plugging in a new one." (D171).

The compositor's part: connecting, disconnecting or reconfiguring one monitor must not blank or re-set the mode of the others, which in practice means atomic mode setting that touches only the outputs that change, and no full reset of the display pipeline on a hotplug.

The base system's part (OS coordinator): what each graphics driver does on a hotplug (the open-source drivers and Nvidia's), measured on the lab desktop when it has a second screen.

Open points are Q166. Created by the OS coordinator from the owner's message; the kit coordinator owns it.

## Done when

- [ ] A second monitor is plugged in and unplugged while the first shows moving content: the first never blanks, flashes or drops a frame beyond a stated bound, on each driver we support; shown in a test
- [ ] What cannot be avoided on which hardware is written down (a shared clock, a link that must retrain, a driver limit)

## Log

- 2026-12-18T01:44Z assigned: kit coordinator
- 2026-12-18T01:44Z Taken by the kit coordinator. Queued with the other compositor work (T106 to T111, T120): it starts when the shell's compositor is built (D66), and its requirements go into that design from the start.
- 2026-12-29T10:36Z assigned: t121-hotplug
- 2026-12-29T10:38Z started
- 2026-12-29T10:39Z The second-screen path exists (T985, behind ROUGE_COMPOSITOR_SCREENS=all, off in the image). Added a kernel-side check to test/screens-check.py (first CRTC never switched, at most 1 refresh missed). Trial with two faults on both processors: desktop run 52502908440.
