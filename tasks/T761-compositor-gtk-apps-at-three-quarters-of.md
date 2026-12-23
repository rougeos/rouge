---
id: T761
title: Compositor: GTK apps at three quarters of their size, a first trial
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-23T11:22Z
---

## Goal

The owner, 2026-12-23, answering T481: "option 3: The compositor scales GTK apps to three quarters, with their font raised; Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style."

This is the first of three steps: a trial in our compositor on one GTK 4 app. The per-client scale of the library our compositor is built on covers surfaces, regions, outputs and pointer events; it does not cover window sizes, the placing of menus, the fractional scale, the input method's rectangle and pointer constraints.

The second step is to know which apps are GTK (shared with T755, which needs the same). The third is the raised font (T482), switched on only together with the first two.

## Done when

- [ ] One GTK 4 app at three quarters under our compositor: resizing, its menus' places, pointer, touch, text input and dragging it between scales, each with a check
- [ ] Text sharpness at scales 1, 1.5 and 2 measured and pictured, GTK 3 at scale 1 included, for the owner to see before anything ships
- [ ] What it costs in the compositor, in lines and in frame time, and whether it is ours or a change of the library
- [ ] What happens to Firefox and other browsers, which read GTK's font but should not be shrunk
- [ ] A report with a go or a no, and the next steps placed in the plan
