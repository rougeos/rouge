---
id: T1530
title: The accent color a person chooses is followed by our own apps
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-25
updated: 2026-12-29T00:15Z
---

## Goal

The accent is the person's to choose: decided in D62 ("a warm yellow accent, configurable by the user"). It is not built for our own apps: the accent and the colors that go with it are fixed values in the theme (kit/design/theme.css).

The setting itself has a place already. The desktop's portal reads it from the appearance file and tells apps of other makers, and a GTK 4 app follows it. Ours read light and dark there, and not the accent.

Found while the steps for T340's check on an image were written.

It waits for the Settings app's design (T372): whether a person picks from a few accents or any color is a question for the owner there. How the other colors are made from the accent can be worked out before.

## Done when

- [ ] Our apps and the desktop's own parts follow the accent that the person chose, while they run and from their first frame
- [ ] The colors that come from the accent (pressed, the ink on it, its tint, the focus ring, the caret) are made from it by one written rule, and stay readable in light and dark for every accent offered
- [ ] An app of ours that never heard of the setting needs no change; a color written by hand beside the accent is found and listed
- [ ] Other makers' apps are told the same accent through the portal, as today
- [ ] Which accents are offered is settled with the owner, in the Settings app's design

## Log

- 2026-12-28T23:19Z assigned: t2386-drawn-icons
- 2026-12-28T23:22Z started: Reading for the plan: where the accent is read, the one rule, the cost of a change, the colors written by hand.
- 2026-12-28T23:25Z The plan is written and with the coordinator.
  - Source: the portal's accent-color, which the renderer already follows; the theme names the chosen color beside ours, so the class compilers keep it and the core fills it in when it draws.
  - One rule in the core makes the dark value, the pressed one, the ink, the ring, the tint and the caret; it gives today's yellow back exactly. By a script over yellow, green, teal, blue, purple and red: ink on the accent 4.6:1 or more, text on selected text 8.1 or more.
  - The marks, the folder icons, the painter's pieces and the list of colors written by hand are in the plan. Building starts now.
- 2026-12-28T23:39Z The rule, the theme and the backend's part are written; the first job compiles and tests them.
  - The theme names each color of the accent as the one a person chose, with ours beside it. Both class compilers keep the name; the core fills it in by one rule (kit/design/accent.md). Plain Node and Python tests pass on the Mac; no Rust was compiled until now.
  - useAccent() is new, for pictures an app draws in code: the folder and file icons take it.
  - The painter names its set by the accent and paces itself: four names in ten seconds are allowed.
  - The renderer needs ten lines, a followed desktop setting may be a color: proposed, not in the pin.
- 2026-12-28T23:48Z The first job: the rule, the theme and both class compilers are right. All their Rust tests pass, and 908 class lists and 84 components give the same in both compilers.
  - It found a fault in the painter's pace: after three accents in a row the fourth name could come a moment too early and be refused, and the last color would never be said. The pause now also waits for room.
  - The behavior check is written (packages/components/test/accent.py): a window, a shell surface, an app behind Flatpak's proxy, the desktop's program, a late portal, none, and the painter's sets. Its first run is going, with the renderer's proposed patch built in.
  - The entry for the owner's later round: Foundations/Color, six accents in light and dark on what carries them.
- 2026-12-29T00:05Z The behavior check's first run (gh-52411422843): 10 of 14 lines pass. Windows, the shell's surface, an app behind Flatpak's proxy and the painter's pieces follow a change; the class colors are there in the first frame.
  - One fault found and repaired: what an app draws in code (folder and file icons) was in our yellow in the first frame, since the app renders before the first view has asked for the accent. It now asks too, and waits no longer than the window does.
  - The fourth line was the check's own fault: with a late portal, light or dark is not known either.
  - The entry was blank in its picture: it now waits for its sheets. A second run is going, and one that measures.
- 2026-12-29T00:15Z What a change of accent costs while an app runs (gh-52413199170; a window with two tables of 10,000 rows and drawn icons, 24 changes each, middle and longest):
  - Another accent: 9.6 ms to the next frame, 12.3 at most; at rest after 27.5.
  - Light to dark: 26.0 ms, 31.6 at most; at rest after 44.2.
  - A frame with no change: 3.6 ms.
  - The other half of that run, a list scrolled before and after, measured nothing: the bench's own stylesheet has no accent. Repaired, started again.
