# The OS part's plan, in order

**Status: the working plan of the OS coordinator, set on 2026-12-18 after the owner's direction below. It is an order of work, not a set of decisions; it changes as bricks land. The board (`tasks/`) holds each item's state.**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on). Things like the search index can wait, and can even be part of the DE layer rather than the core OS layer." And: "Let's make sure we have a clear plan that is properly prioritized and that we act on. I feel like you've gotten lost in the weeds a little bit."

So one test decides what the OS part works on next: **does it unblock someone building on top of the image?** Work that only makes an existing brick better waits, unless it loses data or breaks a boot.

## What stands today

Built, on `main`, tested in every build and checked on the lab desktop: the image built from source on both architectures; start-up under a signed kernel image; updates and going back; accounts with one encrypted folder per user, sized and stress-tested; Flatpak apps per user from Flathub; compressed memory; the Nvidia image; a test compositor drawing on the lab desktop's Nvidia card.

Missing for others to build on: there is no session for a desktop to run in, no desktop in any image, no quick way to try a desktop build on our OS, no VM with a screen on the Macs the desktop is developed on, and no written way to add a machine family's hardware support.

## The bricks, in order

| # | Brick | Why it is a brick | Task | State |
| --- | --- | --- | --- | --- |
| 1 | A signed-in user's graphical session: logind session, the user's services, one named unit for the compositor, running as the user | The desktop needs a place to run; today only root's test tool starts a compositor | T208 | started |
| 2 | Our OS in a VM on an Apple Silicon Mac, with a screen | The desktop is developed on Macs; it cannot be tried on our OS there today | T209 | started |
| 3 | A quick loop for trying a desktop build on a running machine, then the desktop as an image element | Without the first, every try costs a 45-minute image build; the second is "the DE on our OS" | T210, with kit's T074 | after 1 |
| 4 | Hardware variants: a written, working way to add a machine family's kernel, drivers and firmware | What the Mac hardware work builds on | T211 | waits for the owner: which Macs first |
| 5 | What the desktop's renderer needs from the Nvidia driver (T129: wgpu on OpenGL finds no adapter) | The desktop on the lab desktop's card | T129 | after 3's list says it matters |

Bricks 1 and 2 do not depend on each other and run side by side. Brick 3 starts when brick 1's session exists.

## Parked, and why

- **File index (T144).** Built and tested on its branch, both outside reviews closed. Not merged: the owner's words above; it will probably live in the desktop layer.
- **"Who holds this?" (T113).** The owner, 2026-12-18: "I don't think I said we needed a whole dedicated service for that. This was more of a guiding principles for OS dialogs (like deleting a file in the files app)." The coordinator had turned the principle (D88) into a privileged service that any local process can reach, and three review rounds went into hardening a surface the principle does not need. Kept on its branch; to be reworked as a library that a system app runs with the user's own rights, probably in the desktop layer. T198 (one shared caller check) loses its reason with it.
- **Later, in this order when the bricks stand:** what the status items need from the base system (T197), the account storage hardening pass (T178, before a first release), swap on disk and hibernation (T086), the sleep rules (T090), localization (T172), a machine that crashes at every start (T054), SMB (T104), stress-test agents (T072).

## Kept running, small

The weekly reviews of performance and of the repository's organization, the board watch, and answers to the desktop coordinator.

## How this plan is kept

The coordinator changes this file when a brick lands or the order changes, in the same change as the board. A new piece of OS work is placed in this order before it starts; if it is not a brick and loses no data, it goes under "later".
