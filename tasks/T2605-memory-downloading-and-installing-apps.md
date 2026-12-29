---
id: T2605
title: Memory: downloading and installing apps in the background neither slows the desktop nor escapes the memory guard
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:17Z
---

## Goal

The services that download and install apps now stand with the desktop's own services, because what stands with the apps is offered to the person to end when memory runs out (T2592).

But the desktop's services come first for the processor and are never paused. A large download that is unpacked may then take processor time from the app in front, and more memory than such work should have.

A place of its own, between the two, is one way: normal weight, a limit on memory, and never shown to the person as an app.

## Done when

- [x] Measured on an image: what an install of a large app does to the app in front, and how much memory it takes, before and after
- [x] Such work has normal weight or less, and a limit; the memory guard never offers it to the person, nor pauses it in the middle of a write
- [x] A row on an image holds both

## Log

- 2026-12-29T12:20Z started
- 2026-12-29T14:03Z Downloading and installing now have a slice of their own, rougeinstall.slice, on branch base/install-slice; the service that answers the desktop stays where it was.
- 2026-12-29T14:03Z Trial on a hosted VM with a 1.4 GiB install: its memory peak went from about 1.45 GiB to 0.78 GiB and the install was no slower; the slowest app openings during it were shorter, the middle ones about the same.
- 2026-12-29T14:24Z Image rows added and seen failing without the change, then holding with it; the memory guard neither pauses nor lists what is in the slice. For the coordinator to read on base/install-slice.
- 2026-12-29T14:28Z Read and in the twenty-ninth joint branch. Measured with an app of 1.4 GB: at its peak an installation takes 0.8 GB of memory and not 1.5, in the same time, and apps opened meanwhile wait less at worst.
  - The coordinator reworded the first point: a paused download would be ended by its own time limit, so it has a limit on memory and is not paused.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z checked: Measured on an image: what an install of a large app does to the app in front, and how much memory it takes, before and after
- 2026-12-29T23:17Z checked: Such work has normal weight or less, and a limit; the memory guard never offers it to the person, nor pauses it in the middle of a write
- 2026-12-29T23:17Z checked: A row on an image holds both
- 2026-12-29T23:17Z done

## Result

On main with image 29. Downloading and installing apps run in a slice of their own with a limit on memory: with an app of 1.4 GB the peak went from 1.5 GB to 0.8 GB in the same time. The memory guard neither offers nor pauses it.
