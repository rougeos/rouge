---
id: D223
title: Other toolkits' apps take our settings everywhere and, behind a switch that starts off, our colors in libadwaita apps; their size beside ours matters more than their look
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D235]
refines: []
specs:
  - desktop/docs/proposals/other-toolkits-look.md
  - specs/kit-plan.md
---

# D223: How far other toolkits' apps are made to look like ours

Apps built on GTK and Qt take our settings (font and size, light or dark, accent, the window buttons' side and order) through the channels those toolkits already read. libadwaita apps can also take our exact colors, behind a switch that starts off. We do not ship themes that restyle their shapes. What the owner asked for beyond that is size: their controls should be about as large as ours, and that is studied before anything is built for it.

**Status:** decided on 2026-12-22 by the owner, answering task T378.

## Context

Most apps on the system that are not ours will come as Flatpaks built on GTK 4 with libadwaita, GTK 3, Qt, Electron or Firefox. The owner asked (2026-12-21): "to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)."

The study, `desktop/docs/proposals/other-toolkits-look.md`, tried it on real apps under our compositor. It found:

- Settings reach almost every app through one channel, the settings portal, Flatpak apps included (the Flatpak part argued from Flatpak's source, not tried). Our session has a portal frontend with no backend today, which also costs GTK apps a wait at start.
- Our colors reach libadwaita apps exactly, through a stylesheet of about 45 lines made from our tokens. Two other desktops ship the same thing. libadwaita's developers call it unsupported.
- Without that stylesheet, libadwaita rounds our accent to one of its own nine.
- Our shapes (corner radii, control heights, the window buttons' look) can be reached only by rules on the toolkits' own selectors, which each release of three projects can break, and libadwaita's layouts assume its own heights.
- Qt apps take our font and colors from one file that Qt reads itself.

## Options considered

1. Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first. The study's recommendation.
2. Settings, and our colors on by default.
3. Settings only.
4. Full themes, shapes included.

## The decision

Option 1. The owner: "Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first", and with it: "Color is fine to propagate. The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."

The question said that the study's smaller leans would follow unless the owner said otherwise, and the owner did not:

- no third-party theme for GTK 3 and plain GTK 4 apps for now (the one considered is under the LGPL);
- GTK's window buttons keep the toolkit's look, on our side and in our order;
- Qt through the one file it reads.

## Why

The owner's reason is in the answer: what matters most is not the exact look of another toolkit's controls but that they are roughly the size of ours.

That sets an aim the study did not chase. It had found that control heights cannot be held by a stylesheet in libadwaita apps (their buttons are 34 px high against our 24 pt), and had looked no further, because it was asking about look. Bringing sizes close by other means (the font size and text scale, a display scale told to those apps, the toolkits' own density settings) is its own study, task T481, and its recommendation goes to the owner before anything is built for it.

## What it costs, and what is accepted

- A backend for the settings portal in our session, a generated stylesheet and a file for Qt are ours to build and keep (task T482).
- The recoloring stylesheet is unsupported by libadwaita and can make an app look wrong. That is why it is a choice, off at first, and steps aside under high contrast.
- Other toolkits' apps keep their own shapes. Our apps have our look; theirs have our font, our colors and our button order.
- "Color is fine to propagate" is read by the coordinator as agreement with sending our colors as option 1 describes, not as a change of the switch's default. If the owner meant the colors on from the start, this record changes.

## Open

- How close in size other toolkits' controls can be brought to ours, and by which means (T481).
- Apps inside a Flatpak sandbox, Electron and Firefox were not tried by the study.

## Links

- `desktop/docs/proposals/other-toolkits-look.md` (the study).
- Tasks T378 (the study), T481 (size), T482 (building it).
