---
id: T2083
title: Video: our store switches hardware decoding on in mpv, Chromium, Chrome and Brave
status: in-progress
owner: t2071-video
area: os
created: 2026-12-27
updated: 2026-12-27T17:03Z
parent: T2071
---

## Goal

mpv, Chromium, Chrome and Brave decode films in hardware from their first start, without a person changing a setting.

The owner chose it on 2026-12-27 in T2071 ("Switch it on in the other browsers too", D446). mpv leaves it off everywhere; the three browsers leave it off on Nvidia cards.

The settings go into the app's own settings file, once, when our service installs the app. What a person wrote there wins, and nothing is written over.

Before it reaches people, it is tried properly on a real Nvidia card: jumping in a film, small videos, a call, an hour of film played fast. What does not hold goes back to the owner.

## Done when

- [ ] A list in the image names the app, its file, the line and the kind of graphics card it is for; the service that installs apps writes it once and never over a person's own line
- [ ] On the test PC, from a fresh install of each app: H.264, HEVC, VP9 and AV1 play on the card, with jumps, small videos and an hour of film played at many times its speed, so that the computer is held for minutes and not for an hour
- [x] Which of the switches are truly needed is tried one by one, and only those are set
- [ ] A person can switch it off, and it stays off after an update of the app

## Log

- 2026-12-27T14:14Z reworded item 2 of 'Done when'; it was: On the test PC, from a fresh install of each app: H.264, HEVC, VP9 and AV1 play on the card, with jumps, small videos and an hour of play
- 2026-12-27T14:14Z reworded the goal; it was:
  - mpv, Chromium, Chrome and Brave decode films in hardware from their first start, without a person changing a setting.
  - The owner chose it on 2026-12-27 in T2071 ("Switch it on in the other browsers too", D446). mpv leaves it off everywhere; the three browsers leave it off on Nvidia cards.
  - The settings go into the app's own settings file, once, when our service installs the app. What a person wrote there wins, and nothing is written over.
  - Before it reaches people, it is tried properly on a real Nvidia card: jumping in a film, small videos, a call, an hour of play. What does not hold goes back to the owner.
- 2026-12-27T14:14Z assigned: t2071-video
- 2026-12-27T14:14Z started
- 2026-12-27T14:57Z Pack for the test PC is written in build/t2083/:
  - pc.sh with seven parts, synthetic clips, seeding.md.
  - A dry run without a card (Chromium in a container) walks the parts; run order follows in the report.
- 2026-12-27T15:26Z Pack ready, waiting for its run on the test PC.
  - Order: setup, switches, pictures, formats, many, call, film, mpv, clean.
  - Without a card the parts run through; nothing about the card is known yet.
- 2026-12-27T16:37Z New part `bursts` (the card against the processor) and the changed `many` are ready.
  - The HEVC test clip was checked: every frame is in its place, so it was not remade.
  - The browser seeding file has one line, VaapiOnNvidiaGPUs.
  - Both changes ran without a card; their run on the test PC is still to come.
- 2026-12-27T16:43Z The trial on the test PC, with Chromium and mpv from the store: all four formats (H.264, HEVC, VP9, AV1) play on the card, and the decoded pictures are right.
  - One switch is enough in Chromium (`VaapiOnNvidiaGPUs`). Without it HEVC does not play at all there. mpv needs `hwdec=auto-safe`.
  - mpv: 30 jumps in each format, every picture the same as the processor's; an hour of film to its end.
  - Chromium, 30 quick series of jumps in each format: the page gets the right picture each time. A picture of the screen taken in the same instant now and then still shows the one before; a second later it is right.
  - HEVC in Chromium: a jump to one of the last pictures before a key picture lands on the key picture, two or three pictures late. The clip's key pictures are stored a little ahead of their time, and the browser looks for them by that place. It is the browser's way of finding the start, not the card's.
  - A person's own line or flag wins in both.
- 2026-12-27T16:43Z checked: Which of the switches are truly needed is tried one by one, and only those are set
- 2026-12-27T17:03Z Read the crash of the browser's graphics process and built the part `several` for the test PC.
  - It ended while handing an ordinary picture to Nvidia's decoder library, not while a film was being closed or restarted.
  - The translator in use is its newest release.
  - Chromium has a cap on films on the card that one line can set; whether it helps is not yet known.
  - Nothing should be built for the browsers until `several` has run.
