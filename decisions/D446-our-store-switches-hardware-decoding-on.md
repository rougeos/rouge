---
id: D446
title: Our store switches hardware decoding on where an app's makers left it off
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D442]
specs:
  - specs/03-app-model.md
---

# D446: Hardware decoding is switched on in other makers' apps

When our store installs mpv, Chromium, Chrome or Brave, it writes the settings that make the app decode video in hardware, where its makers left that off. A person's own setting wins.

**Status:** decided on 2026-12-27 by the owner, answering task T2071. Built since (T2083).

## The question

Every app that plays video should decode it in hardware ([D442](D442-apps-decode-video-in-hardware.md)). A trial on a computer with an Nvidia card showed three kinds of apps:

- GNOME's player does it as it is downloaded.
- mpv can, and its makers leave it off on every computer.
- Chromium can on Nvidia cards once two hidden switches are set. Without them it plays with the processor, and HEVC films not at all.

## Options

1. For mpv only, and not in browsers that are not ours. The coordinator's advice.
2. **In the other browsers too** (chosen).
3. Change nothing in other makers' apps, and ask their projects.
4. Neither.

## Why

The owner chose the second without a further reason. It follows from D442, whose goal is every video app.

The advice against it was that Chromium's makers say the switch can crash the browser, and that a crash would then come from a setting of ours in a program that is not ours.

## What it costs

- A fault that these switches bring is ours to notice and to answer for. So they are tried first on a real card, with jumps in a film, small videos, calls and an hour of film played fast. If something does not hold, the owner is asked again.
- A short list to keep: which app, which file, which line, for which graphics card. A line goes when the app's makers switch it on themselves.

## What the trial showed

The browsers were tried with Chromium on a computer with an Nvidia card.

- With one of the two switches Chromium decodes video on the card. The other is not needed.
- An AV1 film beside one of another format can end the browser's graphics process on these cards. So AV1 is left to the processor there (`--disable_accelerated_av1_decode`). With that it did not happen in any try, also with films that were looped and opened anew.
- The limit: AV1 costs processor time, and the cause is not repaired. It is not known whether the fault is in the card maker's library or in what our translator hands it.
- An update of a browser can drop a switch without a word. So it is looked at by hand each week ([apps-service.md](../os/docs/apps-service.md)).
- Chrome and Brave were not played, only Chromium's source was read.

## Asking other projects

The same question asked whether other projects may be asked for small changes, one at a time, after a trial has shown that the change is what is missing, and with the text shown to the owner first. The chosen answer adds to the recommendation and does not speak against this part, so it stands as recommended. That is the coordinator's reading.

## Links

- [03-app-model.md](../specs/03-app-model.md); tasks T2071 (the trial) and T2083 (building it).
