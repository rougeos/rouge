---
id: T2071
title: Video: every video app decodes in hardware, on each kind of computer
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-31T04:34Z
blocked: X11 apps are on main (T919). Left: films measured in four players on the test PC.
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

## Choice

Films decoded by the hardware: may our store switch on what an app's makers left off, and may we ask other projects for small changes?

I tried four apps on the test PC, which has an Nvidia card:
- GNOME's player uses the card for H.264, HEVC, VP9 and AV1, with nothing changed.
- mpv can do the same, but its makers leave it off. One line in its settings turns it on.
- Chromium leaves it off for Nvidia cards. With two hidden switches it worked for all four. Without them, HEVC films do not play at all.
- VLC opens no window on our system yet. It only speaks the old window language, X11, and our part for such apps is not finished. That is a separate piece of work.

- **a) Switches of other people's apps.** I recommend yes for mpv: our store writes that one line when it installs mpv, in the careful form its makers offer, and a person's own setting wins.
- For Chromium, Chrome and Brave on Nvidia I recommend no. Its makers say it can crash, and a crash would come from a setting of ours in a browser that is not ours.
- In our own browser we try it properly first (jumping in a film, video calls, an hour of play), and switch it on when it holds.
- **b) Asking other projects.** I recommend yes, one at a time: only after a trial has shown that the change is what is missing, and you see the text before it goes out. The first would be Firefox on Macs, about 25 lines that only Mozilla can take. For Chromium you have already said yes.

1. Both as recommended (Recommended)
2. Switch it on in the other browsers too
3. Change nothing in other people's apps, but do ask their projects
4. Neither

Lean: 1

## Answer

- 2026-12-27T14:03Z option 2: Switch it on in the other browsers too

## Thread

- 2026-12-27T14:04Z agent: Recorded as D446. Our store will switch it on in mpv, Chromium, Chrome and Brave (T2083). First I try it properly on the Nvidia card: jumping in a film, small videos, calls, an hour of play. If something does not hold, I come back to you. I read your answer as a yes to the second point too: we may ask other projects for small changes, one at a time, and you see the text first.

## Done when

- [x] The table, each cell with its source or with the picture and the counter that show it
- [ ] On the test PC: what each app does, measured as it comes from the store
- [x] The ways to reach the apps that do not, with a recommendation, and the owner's questions among them asked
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
- 2026-12-27T13:57Z Tried on the test PC (Nvidia), as the apps come from Flathub:
  - Showtime: decodes in hardware, all four formats
  - mpv: not as installed; yes with hwdec set, all four
  - Chromium: not as installed, and HEVC does not play; with its Nvidia switches, the card's decoder for all four (picture correctness not checked)
  - VLC: no window. It speaks X11 only, and our Flatpak does not yet give an X11 app its server (T919), so this holds for every X11-only app
  - Page updated, with D444 and D445; Intel, AMD and Mac are still read, not tried
- 2026-12-27T13:57Z asked: Films decoded by the hardware: may our store switch on what an app's makers left off, and may we ask other projects for small changes? I tried four apps on the test PC, which has an Nvidia card: - GNOME's player uses the card for H.264, HEVC, VP9 and AV1, with nothing changed. - mpv can do the same, but its makers leave it off. One line in its settings turns it on. - Chromium leaves it off for Nvidia cards. With two hidden switches it worked for all four. Without them, HEVC films do not play at all. - VLC opens no window on our system yet. It only speaks the old window language, X11, and our part for such apps is not finished. That is a separate piece of work. - **a) Switches of other people's apps.** I recommend yes for mpv: our store writes that one line when it installs mpv, in the careful form its makers offer, and a person's own setting wins. - For Chromium, Chrome and Brave on Nvidia I recommend no. Its makers say it can crash, and a crash would come from a setting of ours in a browser that is not ours. - In our own browser we try it properly first (jumping in a film, video calls, an hour of play), and switch it on when it holds. - **b) Asking other projects.** I recommend yes, one at a time: only after a trial has shown that the change is what is missing, and you see the text before it goes out. The first would be Firefox on Macs, about 25 lines that only Mozilla can take. For Chromium you have already said yes. (1: Both as recommended (Recommended); 2: Switch it on in the other browsers too; 3: Change nothing in other people's apps, but do ask their projects; 4: Neither)
- 2026-12-27T13:57Z Tried on a PC with an Nvidia card: Showtime decodes all four formats on the card as it is; mpv and Chromium do once a setting is changed; VLC opens no window, since X11 apps still wait for our Flatpak's half of T919.
- 2026-12-27T13:57Z checked: The table, each cell with its source or with the picture and the counter that show it
- 2026-12-27T13:57Z checked: The ways to reach the apps that do not, with a recommendation, and the owner's questions among them asked
- 2026-12-27T14:03Z answered: option 2 (Switch it on in the other browsers too)
- 2026-12-27T15:08Z dav1d 1.6.0, the software decoder for AV1, was read at the owner's pointer (https://jbkempf.com/blog/2026/dav1d-1.6.0/, 26 December).
  - It matters where a computer has no AV1 decoder of its own, such as Macs with an M1 or M2.
  - Its makers report less memory (6 to 17 % at 1080p) and small gains with few threads (2 to 3 % with 4 or 8), large ones only with 32 threads and more; nothing is said about Apple's chips.
  - Our base has 1.5.4 from freedesktop-sdk, and apps have their runtime's. Both bring the new one with their next update; we change nothing ourselves. To look at when the base moves (T1693).
- 2026-12-27T16:57Z blocked: Waits for two others. The browsers' setting: T2083's trial, whose agent looks into the graphics process that ends with twelve films at once. VLC: it opens no window until apps of the older display system are let in (T919, after T527).
- 2026-12-27T17:32Z Correction to the blocked line above: with several films of different kinds at once on the card, the browser's graphics process can end. It is not about the number twelve.
- 2026-12-27T17:32Z blocked: Waits for two others. The browsers' setting: T2083's trial (with several films of different kinds at once on the card, the browser's graphics process can end). VLC: it opens no window until apps of the older display system are let in (T919, after T527).
- 2026-12-28T11:19Z blocked: Waits for VLC's window: apps of the older display system are let in with T919, after T527 is on main. The browsers' setting is decided (T2083, done).
- 2026-12-31T04:34Z blocked: X11 apps are on main (T919). Left: films measured in four players on the test PC.
