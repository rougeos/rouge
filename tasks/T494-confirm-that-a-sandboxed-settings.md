---
id: T494
title: Confirm that a sandboxed Settings provider can exchange messages on the image
status: done
owner: unassigned
area: os
created: 2026-12-22
updated: 2026-12-22T13:36Z
parent: T489
---

## Goal

The signed provider trial in T489 and T491 passed on arm64 Fedora with Flatpak 1.18.6. The image carries patches. Check its private command channel before we depend on it for Settings.

Use a disposable per-user test app without optional permissions. The first check can use a tiny shell peer and the existing OS guest fixture.

## Done when

- [x] The host can read an initial state over ordinary pipes, request a change and read confirmation under the image’s launch policy.
- [x] Report what differs from the unmodified Flatpak trial, including any missing prerequisite.

## Log

- 2026-12-22T13:36Z started
- 2026-12-22T13:36Z Coordinator: checked on the lab PC (x86_64, main's development image, our Flatpak 1.18.6 with its patches, the dev account signed in), with the image tests' own offline test app (a runtime holding only bash; its one permission is cut to ~/user by the ceiling), installed per user from a signed local repository. A host program run as the person started it with flatpak run and talked to it over the app's standard input and output.
  - Result: it works as on the unmodified Flatpak. The initial state is read 0.03 s after the start; a change is requested and confirmed; 1,000 request and reply rounds all right, about 9 microseconds each; one reply of 1 MiB in one line arrives whole.
  - Ends: the peer sees the end of its input when the host closes its side and exits 0; after flatpak kill the host reads end of file at once and the exit status is 137.
  - What differs from the trial on stock Flatpak: nothing in the channel. Two things to know: the instance's record stays in flatpak ps for a few seconds after the process is gone (do not use it to decide that a provider is alive: use the pipe), and nothing was granted or needed.
  - Not checked here: aarch64, and a provider on the real runtime with Node (the apps coordinator's own trial covers Node on stock Flatpak).
  - Cleaned up: the app, its runtime, the remote and the scratch folder are removed; no failed units
- 2026-12-22T13:36Z checked: The host can read an initial state over ordinary pipes, request a change and read confirmation under the image’s launch policy.
- 2026-12-22T13:36Z checked: Report what differs from the unmodified Flatpak trial, including any missing prerequisite.
- 2026-12-22T13:36Z done
