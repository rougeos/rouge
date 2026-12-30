---
id: T2732
title: Web engine: pages are shut in on Linux, by the engine's own protection
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:49Z
parent: T1662
---

## Goal

Our web engine runs today with its own protection switched off, as our documentation says. A page that breaks into its process can do what the app can.

The browser is meant for daily work on the M1 laptop. Nobody should sign in to an account in it before this is done.

The trial with a ready-made Chromium (T1674) showed that it can be done on our system with no new permission: the engine asks Flatpak for one smaller sandbox for its pages, and keeps its own filter on.

The first question is whether our ready-made engine can do the same without being built from source. If it cannot, the smallest change it needs is written down with what a build costs.

The stricter form, with no network in that place and file rules for each page, comes after it where it needs a change in the engine itself.

## Done when

- [ ] In a packaged app on our image, each page's process has the engine's filter on and lives in a smaller sandbox, on both processor types and with 16 KiB memory pages
- [ ] Where that protection cannot start, no page is shown and the app is told why; nothing runs unprotected instead
- [ ] The probe of T1676 reaches no file of the person's or the app's, no bus and no other page's process from a page's place; what it can still reach is written down
- [ ] Start of the engine, a new page and memory are measured with it and without it
- [ ] Read by both outside readers before it lands

## Log

- 2026-12-30T05:57Z started
- 2026-12-30T05:57Z Reading the plan and the engine's start. First question: can the ready-made engine use Flatpak's smaller sandbox for its pages.
- 2026-12-30T06:00Z Read the helper that packaged Chromium programs use (zypak v2025.09, BSD). Next: a real Flatpak sandbox with our own engine, in a Linux build machine first (arm64), then a hosted x86_64 runner.
- 2026-12-30T06:49Z arm64, Linux build machine, real Flatpak with only the network permission, our ready-made engine:
  - with its protection switched on and nothing else, it refuses to start, so no page is shown
  - with zypak, the first failure is only a missing variable that the framework clears
  - A hosted x86_64 run of the same trial is going (gh-52697766647).
