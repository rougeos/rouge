---
id: D159
title: "DRM: at launch, the best quality any Linux browser gets; our own Widevine agreement; no hardware-level DRM for now"
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/30-drm-media.md
---

# D159: DRM: at launch, the best quality any Linux browser gets; our own Widevine agreement; no hardware-level DRM for now

At launch, every major streaming service plays in a browser at the best quality any Linux browser gets, and we say openly that Netflix in 4K and HDR is not available. Our own browser gets Widevine under our own agreement with Google; hardware-level DRM is not pursued for now.

**Status:** decided on 2026-12-17 by the owner, who chose "Yes, all five" for the five recommended steps put to them on the task board (T059), and added: "We already have a funded company. How much is the application for widevine?" It refines [D145](D145-drm-media-playback.md), which set full DRM support as the goal.

## Context

D145 asks for full DRM support for media playback, with full Netflix support in the browser as the target. Research on 2026-12-15 ([spec 30](../specs/30-drm-media.md)) found what stands between that goal and a new OS:

- Every major service plays today in Chrome or Firefox on Linux, at the software level of Google's Widevine. Netflix's own page gives up to 1080p there, without 4K or HDR.
- A browser of our own may not use Widevine without its own agreement with Google. Google charges no fee for it; the agreement's text is not public; the one documented application by a small open-source browser took about four months and was refused, in 2019. Whether that would happen today is not known.
- 4K and HDR on Netflix need the hardware level. That takes a trusted component from the chip maker, a key installed in the laptop maker's factory, Google's device licence and certification of each model. An OS cannot add any of it to a machine after it is sold, and no independent desktop OS has it.

## Options considered

The research ranked the paths (spec 30 section 11) and put five steps to the owner, each of which could be accepted or not:

1. The launch bar: every major service plays at the best quality any Linux browser gets, and we state that Netflix 4K and HDR are not available. The alternative was to hold the launch bar at 4K and HDR, which no step within our control reaches.
2. Apply for Google's browser agreement once a company and a public build of the browser exist. The alternatives were to apply earlier, with nothing to show, or not to apply and rely on other browsers.
3. Do not pursue the hardware level now; revisit it with the hardware certification programme ([D136](D136-certified-for-rouge.md)). The alternative, offered as its own option on the task, was to start talking to a laptop maker now.
4. Until our browser has Widevine, suggest Chrome or Firefox at first run, installed from Flathub. The alternative was to ship one of them in the image.
5. On Windows, our browser uses the DRM built into Windows, after a technical check of how our browser embeds its engine (spec 30 section 6.4).

## Decision and reasons

The owner accepted all five. No reason was given beyond the choice itself; the reasons below are the research's, which the owner had in front of them.

- The launch bar is the best that can be promised honestly: it is what Linux browsers get today, and the step above it depends on contracts with Google, chip makers and a laptop maker.
- The application is free and slow, so it is worth making as soon as it can succeed. The owner's note settles one of its two conditions: the company exists and is funded. The other condition, a public build of our browser, is not met yet.
- The hardware level is a business matter that only makes sense with a laptop maker, which is what the certification programme is for.
- Suggesting a browser at first run needs nobody's permission; shipping Chrome in the image would need Google's.

## Costs and consequences accepted

- Netflix in 4K and HDR is not available at launch, and that will be said openly.
- Our browser may be refused by Google, or wait for months. Until it has an agreement, protected video plays in Chrome or Firefox, not in our browser.
- On Windows and macOS, a custom browser build must also pass Widevine's check of the browser itself, which for a build like ours goes through a commercial certification with an audit (spec 30 section 6.1). Its price was not found.
- The application itself is the company's step: it is made by the owner or someone acting for the company, not by an agent.

## Still open

Not part of this decision, and left in spec 30 section 12: the services' own policies (point 6), codec patents (point 7), and the technical check behind step 5.

## Links

- Refines [D145](D145-drm-media-playback.md).
- Detail: [spec 30](../specs/30-drm-media.md).
- The question as asked: task T059; tracker Q143.
