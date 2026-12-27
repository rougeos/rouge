---
id: T2071
title: Video: every video app decodes in hardware, on each kind of computer
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T13:44Z
parent: T1737
---

## Goal

Every app that plays video uses the part of the computer made for it, on each kind of computer: a Mac, and PCs with Intel, AMD or Nvidia graphics.

The owner, 2026-12-27, answering T1737: "What's the missing piece we need for browsers/VLC? We need all videos apps to do hardware decoding."

First a page, then what follows from it:

- One table: the apps people use most for video (Firefox, Chromium and those built on it, our own browser, VLC, mpv, players on GStreamer, video calls, Electron apps) against each kind of computer. For each: does it decode in hardware today, as it comes from the store, with nothing set by hand?
- For each "no", the reason: a driver that is not in the app's runtime, a setting that is off, a permission, a codec that is missing.
- For the Mac's missing piece, the ways to give it, with license, upkeep and which apps each one reaches.
- What we can do for all apps at once, so that nobody has to change a setting.

What was read before is in T603 and T1737.

## Done when

- [ ] The table, each cell with its source or with the picture and the counter that show it
- [ ] On the test PC: what each app does, measured as it comes from the store
- [ ] The ways to reach the apps that do not, with a recommendation, and the owner's questions among them asked
- [ ] A test holds what works: an app that stops decoding in hardware is noticed

## Log

- 2026-12-27T13:30Z started
- 2026-12-27T13:31Z Reading started: runtime extensions in freedesktop-sdk, Flathub manifests, the apps' own sources for their decoder defaults
- 2026-12-27T13:35Z First reading done, by the sources, nothing run yet:
  - Firefox release: VA-API decoding blocked on every Nvidia card; Vulkan Video off outside Nightly
  - Chromium: Nvidia skipped by a default-off feature; its GPU sandbox opens no video or media device on desktop Linux
  - mpv: hardware decoding off by default
  - Totem and Clapper build their own GStreamer and do not load the runtime's plugins
  - FFmpeg's V4L2 request support (PR 20847) still open, marked work in progress
- 2026-12-27T13:43Z First version of the page and the test PC script are written; nothing has run on real hardware yet.
  - By the sources: Intel and AMD mostly work as installed; mpv does not; VLC does no AV1
  - Nvidia: Firefox and Chromium refuse by default
  - Mac: the browsers' own inner sandboxes do not open the decoder's media device, so a translating library alone may reach only VLC and mpv
  - Next: the run on the test PC, then the page is finished
- 2026-12-27T13:44Z Page extended with the translator question, by the sources, not tried:
  - One GL runtime extension can serve every app; our Flatpak would need a few lines to pick it
  - Firefox's sandbox blocks the media-request calls, so no translator works in the downloaded Firefox without a change in Firefox
  - Chromium's sandbox blocks the device files; whether a translator gets round it is not known
  - Recommendation on the page: use the existing GPL-3.0 library as a separate extension rather than write one; the choice is the owner's
