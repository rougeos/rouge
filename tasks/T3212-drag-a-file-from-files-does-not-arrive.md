---
id: T3212
title: Drag: a file from Files does not arrive in Chromium on Wayland
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:04Z
parent: T3142
---

## Goal

A file dragged from Files into a web page in Chromium arrives there, as it does in other apps.

Seen on a virtual Mac with the image of fa61d2fd1a (desktop 97), several times in a row:

- Chromium from Flathub, as it starts by itself (Wayland): the page is told of no drag and no drop, and nothing is granted to the app
- The same page in the same Chromium made to run on X11 gets the file
- Text Editor (GTK 4) on Wayland gets it; GTK 3, GTK 4 and Qt on X11 get it too

A guess, not verified: Chromium reads the data as the drag comes over it and tells the page only after that. The desktop holds such a read until the drop (T3147), so both wait.

## Done when

- [ ] The cause is known
- [ ] A file dragged from Files into Chromium on Wayland arrives in the page at the drop
- [ ] Nothing of a drag is readable by a sandboxed app before the drop, as today (T3147)
- [ ] The same is tried once with an Electron app on Wayland

## Log

- 2027-01-02T08:35Z started
- 2027-01-02T08:36Z Reading Chromium's Wayland drag code (public source): 159, the current Flathub release, reads every offered type as the drag enters, tells the page only when all reads have ended, and forgets the drag if the drop or leave comes first. 160 and later defer the drop until the reads end. Being tried with real builds under our compositor.
- 2027-01-02T09:02Z Cause shown with real builds under the compositor headless (arm64, software), a probe dragging files into a page.
  - Chromium 159 (Flathub, and the upstream build of the same version) and Electron 45 read every offered type as the drag enters and tell the page only when the reads end. Held reads end only after the drop, and they forget the drag at the drop: the page is told nothing.
  - Unheld, the same builds get the file.
  - Chromium 160 and 161 upstream defer the drop and get the file with the reads held, as today. Electron 46 beta (160) gets dragenter and dragover but no drop, five of five.
  - No repair built: each one for 159 answers a read before the app is told of the drop. Options go to the coordinator.
- 2027-01-02T09:04Z The coordinator's judgment on the cause:
  - Chromium itself is repaired by its next version, 160, without a change of ours. An app in a sandbox is still told nothing of a drag's content before the button is let go.
  - Apps built on Electron stay broken with that alone, so a short trial: once the file is let go over an app that accepts it, the app gets the content first and then the word that it was dropped.
  - Nothing of the trial lands before the base system's coordinator and both outside readings have judged it.
