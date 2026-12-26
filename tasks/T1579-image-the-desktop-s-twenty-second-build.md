---
id: T1579
title: Image: the desktop's twenty-second build
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T07:16Z
parent: T1566
---

## Goal

The desktop's twenty-second build (e5daecf6f) goes into the image. The twenty-first is left out: it had a fault at the screen's edges, which this one repairs.

What a person may notice: the desktop and the apps go on drawing at their pace while the processors are full or while one app is slow. The menu bar's outermost pixels have the right color.

- The threads that draw ask the kernel for short turns (T1577, T1578).
- An app's picture is taken into a frame once it is finished (T1573).
- The blur asks less of the graphics driver.

## Done when

- [x] The image is built from e5daecf6f on both architectures, and the full run is green
- [x] Seen on the test PC: the desktop starts, its apps come back in place, and the menu bar's edges have the right color
- [x] Read on the test PC: the drawing threads have their short turns, and frames hold their pace with the processors full

## Log

- 2026-12-26T04:15Z started
- 2026-12-26T04:15Z Branch base/desktop-22: the twelve pins at e5daecf6f, and test G3 now reads that the threads that make a frame have their short turns. The full run goes.
- 2026-12-26T05:17Z checked: The image is built from e5daecf6f on both architectures, and the full run is green
- 2026-12-26T05:17Z The full run is green on both architectures (51895474215, 261 checks passed, none failed). It lands on main now.
  - In the started image the compositor's drawing thread has turns of 0.3 ms, the menu bar's drawing and JavaScript threads 0.5 ms, and every other thread the usual one.
- 2026-12-26T07:11Z checked: Seen on the test PC: the desktop starts, its apps come back in place, and the menu bar's edges have the right color
- 2026-12-26T07:11Z main's run 51901931778 is read: 261 pass, 6 recorded, none failed. Its image is on the test PC (1.20261226.5429).
  - The desktop starts and its apps come back in place; the menu bar and the strip are clean to the screen's edges.
  - The desktop's trials have run against the real session; their files are with the desktop's coordinator.
  - The readings of T274 are being taken.
- 2026-12-26T07:16Z checked: Read on the test PC: the drawing threads have their short turns, and frames hold their pace with the processors full
- 2026-12-26T07:16Z done

## Result

The desktop's twenty-second version is in the image and seen on the test PC. Its drawing threads get their short turns, and with the processors full the frames hold their pace, within the target that was missed before.
