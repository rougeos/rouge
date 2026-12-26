---
id: T1413
title: Preview — Follow a first image after closing the last window
status: done
owner: Preview launch review
area: apps
created: 2026-12-24
updated: 2026-12-24T11:17Z
parent: T103
---

## Goal

Trace a picture from Files through the current package entry, closing its only window and opening another from Files. Check what the source on main actually starts, what runs only in the packaging trials, and what a second launch would see after closing the first.

Keep the choice of what to do with simultaneous documents in T685 separate.

## Done when

- [x] Identify the first missing step on the ordinary path to an installed launch. Compare main with the generated entry in T1014 and the reader in T1026. Reuse existing evidence where it covers the same step.
- [x] Try two consecutive launches with generated images in the existing controlled host if possible. Check whether the second opening shows the right document and its own size. Report the limits of the test and a small next step.

## Log

- 2026-12-24T11:10Z started: Tracing the current Files and Preview entry points against T1014 and T1026. I will check two pictures in sequence with a local controlled host where available.
- 2026-12-24T11:10Z The earliest gap is in Files. Its table enables Open only on a directory, and the browser passes openFolder. The existing single-row controller is separate from the live table.
  - Preview on main still lacks a Kit declaration and main entry. T1014 supplied both in scratch and T1026 used that same entry. I will compare a second request to that entry with a fresh process.
- 2026-12-24T11:13Z Kit packaging on the current Preview folder stops at missing kit.id. Giving the scratch copy only the trial declaration and icon reaches a missing src/main.tsx.
  - Today's launcher rejects both old trial bundles because neither carries the Kit interface version. Rebuilding current Preview in scratch with the T1026 declaration and unchanged trial entry produced an interface 1.0 bundle.
- 2026-12-24T11:13Z checked: Identify the first missing step on the ordinary path to an installed launch. Compare main with the generated entry in T1014 and the reader in T1026. Reuse existing evidence where it covers the same step.
- 2026-12-24T11:14Z I invoked the separate Files single-row controller twice with selected JPEG names. Its requests retained the original presses and exact file bytes, including punctuation and a non-ASCII name. Kit received no fixed app ID.
  - The native delivery reply was controlled. The two paths are inputs for the reader rehearsal.
- 2026-12-24T11:16Z All eight Linux arm64 controlled cases finished. In two successive fresh Node processes each package showed its own JPEG name, pixels and original size, 1200 × 900 then 4000 × 3000. Both fit to 720 × 540 with different pixel hashes.
  - The two real helpers exited each time. The selected file closed once and no file or parent descriptor remained. The controlled last-close sequence acknowledged shutdown and exited. Pixel release on process teardown was not directly observed.
- 2026-12-24T11:16Z Keeping the process alive after an injected windowclosed removed the first window and released its pixels once. The unchanged trial entry then explicitly declined the second request with no second read or image. The separate close check released the second picture once too.
  - Neither trial sets runsWithoutWindow. That synthetic sequence differs from Kit ending the process on last close. It does not show an installed relaunch failure.
- 2026-12-24T11:17Z The current rebuild also sent each document’s own window title. I suggest wiring T644 single-file Open to useOpenRow with choice and failure handling, preserving existing directory navigation. Check a single delivery per press at Kit before exposing the action. T103 separately needs an actual read-only package and launch entry.
  - Reproduction and traces are in build/t1413. No install, real window, session bus relaunch, activation during shutdown, Flatpak grant, sibling isolation, actual geometry or x86_64 check. T685 remains separate.
- 2026-12-24T11:17Z checked: Try two consecutive launches with generated images in the existing controlled host if possible. Check whether the second opening shows the right document and its own size. Report the limits of the test and a small next step.
- 2026-12-24T11:17Z blocked: Awaiting Apps review of the path trace and controlled launch evidence.
- 2026-12-24T11:17Z unblocked
- 2026-12-24T11:17Z Read the package failures, both trial versions and the eight opening and cleanup records. The two fresh processes drew different pictures with the right source dimensions. I checked the recorded digests.
- 2026-12-24T11:17Z done

## Result

The browser still opens folders only. The separate file action preserved the selected name in both calls. The unchanged Preview folder has no Kit declaration or app entry. Rebuilding the trial entry against current Kit worked.

The eight controlled arm64 cases included two fresh processes opening different pictures. An installed launch and the handoff during shutdown remain unverified.
