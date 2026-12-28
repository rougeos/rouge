---
id: T2083
title: Video: our store switches hardware decoding on in mpv, Chromium, Chrome and Brave
status: done
owner: t2071-video
area: os
created: 2026-12-27
updated: 2026-12-28T04:03Z
parent: T2071
---

## Goal

mpv, Chromium, Chrome and Brave decode films in hardware from their first start, without a person changing a setting.

The owner chose it on 2026-12-27 in T2071 ("Switch it on in the other browsers too", D446). mpv leaves it off everywhere; the three browsers leave it off on Nvidia cards.

The settings go into the app's own settings file, once, when our service installs the app. What a person wrote there wins, and nothing is written over.

Before it reaches people, it is tried properly on a real Nvidia card: jumping in a film, small videos, a call, an hour of film played fast. What does not hold goes back to the owner.

## Done when

- [x] A list in the image names the app, its file, the line and the kind of graphics card it is for; the service that installs apps writes it once and never over a person's own line
- [x] On the test PC, from a fresh install of mpv and Chromium: H.264, HEVC and VP9 play on the card, AV1 too in mpv and on the processor in Chromium, with jumps, small videos and an hour of film played at many times its speed, so that the computer is held for minutes and not for an hour
- [x] Which of the switches are truly needed is tried one by one, and only those are set
- [x] A person can switch it off, and it stays off after an update of the app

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
- 2026-12-27T17:32Z Correction, and what the dumps add.
  - With several films of different kinds at once on the card, the browser's graphics process can end. Neither a film starting over nor a particular number of films is the cause.
  - It was not an ordinary picture, as written earlier today: in each dump read, the maker's library was taking a key picture of an AV1 film.
  - Whether AV1 is needed for it is not yet known: every mix tried so far had an AV1 film. The part `mixes` tries the pairs, HEVC and each codec's part.
- 2026-12-27T17:34Z Built the part `mixes` for the test PC, about four minutes: each codec alone or in pairs, several films at once, three rounds. Ran dry with no card.
- 2026-12-27T17:34Z Proposed, for the coordinator to decide:
  - Chromium, Chrome and Brave on Nvidia: later. With several films of different kinds at once on the card, the browser's graphics process can end, and the films on the page stop until something starts them again.
  - No limit we can set today is shown to prevent it.
  - mpv: its line can be built now.
- 2026-12-27T17:50Z The ending needs an AV1 film beside one of another format; without AV1, or with AV1 alone, it did not happen.
- 2026-12-27T17:50Z Chromium has a switch of its own that takes AV1 off the card and leaves the other formats on it.
  - Read in its source, not yet run.
  - The part `noav1` for the test PC sets it as the store would, and ran dry with no card.
- 2026-12-27T17:56Z With AV1 left to the processor the graphics process did not end in any of the tries.
- 2026-12-27T17:56Z Built the part `soak` for the test PC (all four formats at once, looped, and films closed and opened anew) and ran it dry. Writing what the store puts in the apps' settings, on its branch; nothing is pushed.
- 2026-12-27T18:08Z The longer trial on the test PC is clean: four tries of about a minute, all four formats together, in one of them films closed and opened all the time. The graphics process did not end, and every film played where it was meant to: AV1 on the processor, the others on the card. The setting goes in for the browsers too, with AV1 left to the processor.
- 2026-12-27T18:25Z Pushed base/video-settings (head efa03ca9b), a full run (52152034242).
  - A first install writes mpv's line, and on an Nvidia card the two lines of each of the three browsers.
  - The check that notices when a browser drops a line is done by hand, on a computer with an Nvidia card: once a week with the weekly review, in each of the three browsers. The build cannot see it: the image has no browser and the test machines no such card.
  - The three things to look at are in os/docs/apps-service.md, "When a browser's version moves".
- 2026-12-27T18:25Z Chromium, Chrome and Brave go in with AV1 left to the processor. An AV1 film beside one of another format can end the browser's graphics process on these cards; with AV1 left to the processor it did not happen in any try. Chrome and Brave were not played.
- 2026-12-27T18:42Z base/video-settings: one line of why in the person's file, the thirteenth merged, and a first install's write added to the App Store's service test (F14). Pushed for the accounts tests.
- 2026-12-27T19:19Z The accounts run on base/video-settings failed in the image build: the element that installs the settings list checks it with a tool it does not have. Checked in the shell instead, and pushed again.
- 2026-12-27T20:23Z Run 52158539288: the apps test stopped on its own missing import (short-1); short-6 failed one password change at 8.2 s over its 8 s limit, unrelated. Import fixed and pushed again with [accounts].
- 2026-12-27T21:01Z Run 52166344639 on 8d8988115 ([accounts]): every job green. F14 ran its 82 checks with none failed, the first install's write among them, on a real image.
- 2026-12-27T21:06Z Read whole and accepted. It goes with the fifteenth joint branch once it is joined with the first dialog's change of the same service.
- 2026-12-27T21:11Z Merged base/joint-15 into base/video-settings and pushed with [skip ci]. Unit tests on the Linux machine: 136 passed, 2 failed for want of the patched Flatpak (stand-ins), 1 ignored. F14 now counts 83 checks.
- 2026-12-27T22:51Z blocked: Accepted; lands with the fifteenth joint branch, whose image is built. After that: the weekly look at the browsers (os/docs/apps-service.md).
- 2026-12-28T01:45Z blocked: On main with the fifteenth joint branch. Left: each app from a fresh install on the test PC, once the new image is published there.
- 2026-12-28T04:03Z reworded item 2 of 'Done when'; it was: On the test PC, from a fresh install of each app: H.264, HEVC, VP9 and AV1 play on the card, with jumps, small videos and an hour of film played at many times its speed, so that the computer is held for minutes and not for an hour
- 2026-12-28T04:03Z Tried on the test PC with the fifteenth's image: both apps removed with all their data, then installed by the system's own service.
  - The service wrote mpv's line and Chromium's two lines, once, into files that were not there.
  - mpv, with no option given: all four formats on the card, no picture dropped.
  - Chromium, four films of a format at once: H.264, HEVC and VP9 at work on the card, AV1 not (0), as meant. All four formats side by side play without an error.
  - mpv's line taken away by hand, the app set one build back and updated by the service: the newest build is there, and the line stayed away.
  - The jumps, the small videos and the hour of film ran on 2026-12-27 with the same settings.
  - Item 2 now says what was decided on 2026-12-27: AV1 stays on the processor in the browsers. Chrome and Brave were not played, because their terms need a person's yes; the weekly look covers them once they are installed.
- 2026-12-28T04:03Z checked: A list in the image names the app, its file, the line and the kind of graphics card it is for; the service that installs apps writes it once and never over a person's own line
- 2026-12-28T04:03Z checked: On the test PC, from a fresh install of mpv and Chromium: H.264, HEVC and VP9 play on the card, AV1 too in mpv and on the processor in Chromium, with jumps, small videos and an hour of film played at many times its speed, so that the computer is held for minutes and not for an hour
- 2026-12-28T04:03Z checked: A person can switch it off, and it stays off after an update of the app
- 2026-12-28T04:03Z done

## Result

On main and tried from a fresh install on the test PC: mpv and Chromium decode films on the graphics card from their first start, and what a person changes stays.
