---
id: D444
title: The piece between apps and a Mac's video decoder is a library of our own, under MIT
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D442]
specs:
  - specs/03-app-model.md
  - specs/os-plan.md
---

# D444: Our own translator to a Mac's video decoder

Players such as VLC and mpv ask for hardware decoding in one language, and the decoder in a Mac with Apple's chip speaks another. The library that translates between the two is written by us, under the MIT license, and the system gives it to every app at once.

**Status:** decided on 2026-12-27 by the owner, in the thread of task T1737. Not built.

## The question

[D442](D442-apps-decode-video-in-hardware.md) says that every app that plays video should decode it in hardware. On a Mac the access alone does that for players built on GStreamer. Browsers, VLC and mpv use an interface called VA-API, for which no part of the system answers there.

A library that answers for it exists as open source, under GPL-3.0. The question was whether to use it or to write one.

## Options considered

1. **One of our own** (chosen).
2. The existing one, built into a separate piece beside the apps.
3. Waiting for the players' own support of the decoder's language, which is under review in one of the libraries they use.

## Why this one

The owner chose it after the coordinator's advice: "Yes, let's write our own then."

The advice rested on the license. A driver of this kind is loaded into the program that plays the video. When that program is closed, combining it with a library under the GPL is a doubtful case. One under MIT can be shipped to every app.

## What it costs

- It is a large piece of work, for each video format, and we keep it up for good. The existing library already plays many test films on the first of these chips.
- VLC and mpv get hardware decoding on Macs later than they could have. The study that said so was finished shortly after the advice was given; the owner was told.
- Whoever writes it does not read the source of the existing library.

## What it does not solve

- **Firefox and Chromium** lock up the part of themselves that decodes video. As they are downloaded today, neither lets it open a Mac's decoder. Our own browser can; for the others the change is their projects' to take. Proposing it is the owner's call.
- **PCs** do not need it: there the decoder is part of the graphics card.

## Links

- [03-app-model.md](../specs/03-app-model.md); tasks T2078 (the library), T2071 (every video app) and T1737 (the access).
