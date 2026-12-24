---
id: T531
title: Wide-gamut (P3) color: how the design's colors are defined
status: in-progress
owner: t531-wide-gamut
area: kit
created: 2026-12-22
updated: 2026-12-24T04:44Z
blocked: the owner's question on richer colors is asked in a design round on a Mac with a P3 screen; nothing to do before
---

## Goal

The owner, 2026-12-22, to the OS coordinator, who relayed it word for word:

"One detail to take into account: we might want P3 color space when possible, which means defining the colors accordingly."

It is a goal in the vision since that day ("Wide-gamut color"); the base's part is the OS coordinator's T529.

The desktop's part, as a study first:
- how the design's colors are written so that a color can be a P3 one, with what an sRGB screen shows derived from it (today every token is an sRGB hex or rgb value);
- what the renderer does with such a color today, on macOS and on Linux, and what it would need;
- what our compositor needs (it has no color management today), and what it must ask of the base;
- what goes to other toolkits' apps, whose formats are sRGB (T481, T482);
- which of our colors would gain anything: the accent and the status colors, or all.

## Done when

- [x] A written study with those five answers, and pictures or measurements where a claim can be shown
- [ ] A proposal for the tokens' form, put to the owner before any token changes

## Log

- 2026-12-22T15:34Z The owner, 2026-12-22, to the OS coordinator, who relayed it word for word: "Other desktop goal: we will need to support color profiles, for image professionals." It joins this study: a profile applied per screen in the compositor, telling color-managed apps the screen's profile, and its settings; the base's part is in T529.
- 2026-12-22T16:07Z The coordinator's provisional note to the OS coordinator for T529, not verified on any machine: from the kernel, the screen's EDID, 10 bits a channel, the connector's color space property and the display's color pipeline; in the image, a library that reads ICC profiles; a machine-wide and a per-user place for profiles, the choice of profile being a setting of the session keyed by the screen. No color daemon, nothing for other toolkits' apps beyond the standard protocol, HDR not asked. This study confirms or corrects it.
- 2026-12-24T02:50Z assigned: t531-wide-gamut
- 2026-12-24T02:51Z started
- 2026-12-24T02:57Z Study written: kit/docs/proposals/wide-gamut.md and wide-gamut-pairs.svg on kit/t531-wide-gamut (Markdown and SVG only, pushed, [skip ci]).
  - The renderer can already draw P3; our class compilers and core cut every token to 8-bit sRGB.
  - P3 gains for green, red and violet (delta E up to 0.12), hardly for the yellow accent (0.025).
  - The owner's question is in section 8, for the coordinator to put.
  - Nothing tried on a screen; no token changed.
- 2026-12-24T02:57Z checked: A written study with those five answers, and pictures or measurements where a claim can be shown
- 2026-12-24T03:04Z The study is on main in e442383d5 (kit/docs/proposals/wide-gamut.md), read by the coordinator against the source.
  - Its question, how far our own colors go on a wide-gamut screen, is best answered by looking. So it goes to the owner as a design round on a Mac, once a token can say such a color (the page's steps 1 and 2).
- 2026-12-24T04:44Z blocked: the owner's question on richer colors is asked in a design round on a Mac with a P3 screen; nothing to do before
