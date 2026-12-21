---
id: T070
title: Choose: what the OS work takes on next
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:07Z
---

## Goal

The base system now installs, boots, updates, signs users in and sleeps on a real machine, and testing on the lab desktop no longer holds anything back.

The coordinator proposes this order for what the OS work takes on next, each as its own task, two or three at a time:

(1) graphics on the lab desktop, so the desktop session's compositor can run on our OS (T069);

(2) Flatpak apps installed per user in the user's folder, as the app model specifies;

(3) snapshots of the user's folders every 15 minutes, the base of safe agent work and of backup;

(4) an installer and first-start setup, replacing today's writing of a disk image;

(5) hardening that is designed but not built: the machine area's key tied to our signed boot, the way out of a restart loop (T054), real signing keys when the owner is ready.

Work already running continues beside it: folders sized to their space (T050), the Nvidia image (T052), shorter builds (T063), sleep (T053).

## Choice

In which order should the OS work take on its next big pieces?

1. As proposed: graphics, then Flatpak apps, then snapshots, then the installer, hardening alongside
2. Installer and first-start setup first, then the rest as proposed
3. Snapshots and backup first, then the rest as proposed
4. Another order (say which to the coordinator)

Lean: 1

## Answer

- 2026-12-17T22:04Z option 1: As proposed: graphics, then Flatpak apps, then snapshots, then the installer, hardening alongside; We also want to test the bare compositor, let's not forget about that. The sooner that works, the sooner we can test our DE.

## Log

- 2026-12-17T06:08Z asked: In which order should the OS work take on its next big pieces?
  - (1: As proposed: graphics, then Flatpak apps, then snapshots, then the installer, hardening alongside; 2: Installer and first-start setup first, then the rest as proposed; 3: Snapshots and backup first, then the rest as proposed; 4: Another order (say which to the coordinator))
- 2026-12-17T22:04Z answered: option 1 (As proposed: graphics, then Flatpak apps, then snapshots, then the installer, hardening alongside); We also want to test the bare compositor, let's not forget about that.
  - The sooner that works, the sooner we can test our DE.
- 2026-12-17T22:07Z The owner chose the proposed order and added that the desktop's bare compositor should be tested on the image as soon as possible (D167). Follow-ups: graphics continues as T069;
  - Flatpak apps per user is T091; the compositor as an image element is the kit side's T074, and the OS side now treats it as the next step after the Nvidia graphics run
- 2026-12-17T22:07Z done
