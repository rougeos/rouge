---
id: D445
title: Our build of Chromium decodes video in hardware on a Mac, and the change is offered to the Chromium project
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D69, D442]
specs:
  - specs/os-plan.md
---

# D445: Our build of Chromium opens a Mac's video decoder

The web engine that our browser and our apps share is built by us with the way to a Mac's video decoder switched on. We try to have the Chromium project take that change.

**Status:** decided on 2026-12-27 by the owner, in the thread of task T1737. Not built.

## The question

Every app that plays video should decode it in hardware ([D442](D442-apps-decode-video-in-hardware.md)). On a Mac with Apple's chip the decoder is a device of its own, beside the graphics card. Chromium has code that can speak to such a decoder, made for other computers. Two things keep it from doing so on a desktop:

- The build for desktop Linux leaves that code out.
- The part of the browser that decodes video locks itself in, and its list of devices does not name the decoder.

So neither the Chromium that people install today nor a library beside it ([D444](D444-our-own-translator-to-a-macs-video-decoder.md)) is enough.

## The decision, in the owner's words

"We'll do a custom Chromium build in our flatpak to support this, and try to upstream it."

## Why

Our own engine is planned anyway ([D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md)), so the change comes with a build that we make in any case. If the project takes it, we do not have to carry it, and other browsers made from Chromium can get it too.

## What it costs

- A change of ours to carry from version to version until the project takes it, which it may not.
- Browsers that people install from elsewhere stay without hardware decoding on a Mac until then.
- Building the engine needs a machine that we do not have. Renting one is asked of the owner separately.

What is sent to the project is shown to the owner first.

## Links

- Tasks T1737 (the access), T2071 (every video app), T1659 (how the engine is built).
