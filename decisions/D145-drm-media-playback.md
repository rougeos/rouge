---
id: D145
title: Full DRM support for media playback; the target is full Netflix support in the browser
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D145: Full DRM support for media playback

Rouge must play DRM-protected media. The goal is full Netflix support in the browser, and the same for the other major streaming platforms.

**Status:** decided on 2026-12-15 by the owner, as a requirement in the vision. Nothing is built or designed, and how far it can be met is not yet known ([Q143](../specs/open-questions.md)).

## The decision, in the owner's words

> "we need full DRM support for media playback. The goal should be full Netflix support in browser, and same for other major platforms."

## Context

Streaming services encrypt their video and release the keys only to a decryption module they trust. In browsers this goes through Encrypted Media Extensions, and for most services on Linux the module is Google's Widevine. Rouge aims at the standard of a commercial product (D139) and builds its own Chromium-based browser (see the vision); a desktop on which Netflix does not work properly would not meet that standard.

## Options considered

None. The owner stated the requirement; no way of meeting it has been compared yet.

## Why

The owner gave no reason beyond the statement. The orchestrator's reading: it follows from D139, since buyers of a commercial desktop expect the streaming services they pay for to work.

## What it costs, and what is not yet known

These are the orchestrator's observations. Facts marked unverified were not checked when this was written.

- **"Full" has two meanings, far apart in cost.**
  - *Playback works.* On x86_64 Linux today, Chrome and Firefox play Netflix through Widevine's software level (L3). This is reachable.
  - *Full quality.* Services limit resolution by how well the device protects the video. With software-level Widevine, Netflix on desktop Linux is limited to a low resolution (720p in most reports, unverified for today). High definition, 4K and HDR require a hardware-backed level (Widevine L1, or Microsoft's PlayReady at its hardware level): keys and decoding inside protected hardware, an encrypted path to the display, and certification of the whole device by the DRM vendor. No general-purpose desktop Linux has this; ChromeOS and Android devices do.
- **Part of this is not engineering.** Hardware-level DRM is granted by Google or Microsoft per device model, under a contract. It needs a company, a relationship, and probably certified hardware, which ties it to the certification program ([specs/27-certification.md](../specs/27-certification.md)).
- **Our own browser needs its own agreement.** Widevine's module is licensed to each browser vendor. A Chromium-based browser of ours cannot simply reuse Chrome's copy; other independent Chromium browsers hold their own agreements with Google.
- **What works in our favour.** A verified boot chain, a sealed and signed OS, and a system the user cannot silently modify (D102, D103) are what a DRM vendor asks of a platform. Most Linux distributions cannot offer that.
- **aarch64.** Whether Google ships Widevine for Linux on aarch64 today is unverified. On Apple hardware nothing of Apple's protected video path is available to another OS.
- **A tension to keep in view.** DRM modules are closed binaries that the OS is asked to trust. The OS is open source (D139) and promises that what runs is what was shipped (D102). Where such a module runs, and that it is delivered and updated as a signed part of the system or of the browser, has to be designed.

## Relation to other decisions

- D139: the product standard this follows from.
- D102, D103: the integrity chain, which a hardware-backed level would build on.
- The browser decision in the vision: the browser is where this is delivered first.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md).
- Open: [Q143](../specs/open-questions.md).
