---
id: D235
title: GTK apps are shown by the compositor at three quarters of their size, with their font raised so that text keeps the system's size
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D243]
refines: [D223]
specs:
  - desktop/docs/proposals/other-toolkits-size.md
  - specs/kit-plan.md
---

# D235: How GTK apps are brought to about our size

The compositor shows apps built on GTK at three quarters of their size, and the font those apps are given is raised by the same measure, so that their text reads at the same size as everywhere else while their controls come close to ours.

**Status:** decided on 2026-12-23 by the owner, answering task T481. Built on 2026-12-24, seen on a real machine and switched on the same day (T761); [D243](D243-every-app-may-read-two-gtk-style-files.md) says how the font reaches these apps and that GTK 3 is included.

## Context

In D223 the owner said what matters in other toolkits' apps: "The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."

The study, `desktop/docs/proposals/other-toolkits-size.md`, measured real apps under our compositor. A GNOME button or text field is 34 px tall against our 24, a menu item 32, the header bar 46 against our 38, a boxed list row 55 against 24. Its text is only 1.13 times ours. Our font alone changes no height in GTK, whose heights are fixed. Qt apps already match ours once they have our font.

## Options considered

1. A stylesheet of about twelve rules that sets GTK's heights to ours, on by default, with a check against each GNOME release. Sharp, and it shrinks nothing else. The rules name GNOME's internal structure, so each release can break one. This was the coordinator's lean.
2. The same stylesheet behind a switch, off at first.
3. The compositor shows GTK apps at three quarters, with their font raised.
4. The font only, accepting controls 1.3 to 1.4 times ours.

The owner compared them in pictures, at a display scale of 2.

## Decision and reasons

Option 3. The owner: "Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style."

## What it costs, and what is accepted

- Everything in such an app shrinks, its pictures and icons too, not only its controls.
- GTK 3 draws at whole scales only, so its windows are softer. The pictures the owner saw were made at a display scale of 2; at 1 the softness is expected to be greater, and the owner is shown it before anything ships.
- The per-client scale of the library our compositor is built on leaves out window sizes, the placing of menus, the fractional scale, the input method's rectangle and pointer constraints. Those are ours to write.
- The raised font reaches every app that reads GTK's font setting. So the font and the scale are switched on together, and only once the compositor knows which apps are GTK.

## What it does not decide

- Firefox and other browsers, which read GTK's font but whose pages would shrink with the window. The trial reports on them.
- Whether every sandboxed app may read the account's GTK stylesheet folders. This decision does not need it; the colors of D223 do. It was part of the same question and the answer did not mention it.

## Links

- Tasks T481 (the study), T761 (the trial), T482 (the settings and the font), T755 (which also has to know an app's toolkit).
- D223, D184.
