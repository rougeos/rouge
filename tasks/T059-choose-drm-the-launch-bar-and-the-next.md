---
id: T059
title: Choose: DRM, the launch bar and the next steps
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T02:21Z
---

## Goal

'Full DRM support' (D145) was researched on 2026-12-15 (specs/30-drm-media.md).

What it found: every major streaming service plays today in Chrome or Firefox on Linux, at the quality those browsers get (Netflix up to 1080p, no 4K or HDR).

Our own browser needs its own agreement with Google for Widevine, which is free but takes months and needs a company. 4K and HDR need hardware-level DRM: a contract with Google and certification of each laptop model with its maker and chip maker, not something a driver can provide.

The coordinator recommends five steps:

(1) the launch bar is that every major service plays at the best quality any Linux browser gets, and we say openly that Netflix 4K and HDR are not available;

(2) apply for Google's browser agreement once a company and a public browser build exist;

(3) do not pursue hardware-level DRM now, and revisit it with the hardware certification program;

(4) suggest Chrome or Firefox at first run, not pre-installed in the image;

(5) on Windows, our browser uses Windows' built-in DRM, after a technical check.

## Choice

Do you accept the five recommended steps for DRM (launch at the best quality Linux browsers get; apply to Google when a company and browser build exist; no hardware-level DRM for now; suggest Chrome or Firefox at first run; Windows' built-in DRM on Windows)?

1. Yes, all five
2. Yes, except hardware-level DRM: start talking to a laptop maker now
3. No, discuss with the coordinator

Lean: 1

## Answer

- 2026-12-17T02:19Z option 1: Yes, all five; We already have a funded company. How much is the application for widevine?

## Log

- 2026-12-17T02:16Z asked: Do you accept the five recommended steps for DRM (launch at the best quality Linux browsers get; apply to Google when a company and browser build exist; no hardware-level DRM for now; suggest Chrome or Firefox at first run; Windows' built-in DRM on Windows)?
  - (1: Yes, all five; 2: Yes, except hardware-level DRM: start talking to a laptop maker now; 3: No, discuss with the coordinator)
- 2026-12-17T02:19Z answered: option 1 (Yes, all five); We already have a funded company. How much is the application for widevine?
- 2026-12-17T02:21Z Answer to the owner's question: Google charges no fee for the Widevine agreement (its own overview page: 'Widevine does not assess any fee for use of its products and services').
  - The real costs are time and one extra step: the one documented application by a small browser took about four months;
  - on Windows and macOS a custom browser build also needs a commercial certification with an audit, whose price the research did not find.
  - The application waits for a public build of our browser and is made by the company, not by an agent. Detail: specs/30-drm-media.md section 6.1
- 2026-12-17T02:21Z done

## Result

The owner accepted all five steps. Recorded as decision D159; the tracker and spec 30 are updated.

What is left (the application itself, the Windows check, the services' policies, codec patents) stays in tracker Q143 for later.
