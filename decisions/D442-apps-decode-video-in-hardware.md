---
id: D442
title: An app that may use the graphics card may also use the computer's video decoder, and every video app should
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D444, D445, D446]
refines: [D184, D190]
specs:
  - specs/03-app-model.md
  - specs/os-plan.md
---

# D442: Video decoded by the part made for it, in every app

An app that may use the graphics card may also use the part of the computer that decodes video. The person is not asked. The goal is that every app that plays video does so, on every kind of computer.

**Status:** decided on 2026-12-27 by the owner, answering task T1737. Not built.

## The question

A video decoder turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays.

On most PCs the decoder is part of the graphics card, and an app that has the one has the other. On a Mac with Apple's chip it is a device of its own. The rules for apps start from "block everything" ([D184](D184-app-permissions-start-from-block-everything.md)), and each kind of device is the owner's ruling, so no app could use it there.

## Options considered

1. **With the graphics card** (recommended, chosen). Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes ([D439](D439-an-app-that-opens-the-camera-directly-waits-for-the-answer.md)).
2. With a switch of its own, seen when the app first starts.
3. Not for now: films play with the processor.

## Why this one

The owner chose the recommended option and added a goal: "We need all videos apps to do hardware decoding."

## What it costs

- A change of ours to Flatpak, which gives an app the decoder's files together with the graphics card's, and a rule that marks those files and never the camera's.
- The decoder is shared by all the apps that use it, as the graphics card is.

## What is open

- **The access alone does not reach every app.** On a Mac, players built on GStreamer can use the decoder as it is. Browsers, VLC and mpv ask for it in another way and need a piece that translates. How it is given to them, and what each app does on PCs with Intel, AMD and Nvidia graphics, is looked at in T2071.
- Making video (the encoder), for calls and recordings, is not part of this ruling.

## Links

- [03-app-model.md](../specs/03-app-model.md); tasks T1737, T2071 and T603.
