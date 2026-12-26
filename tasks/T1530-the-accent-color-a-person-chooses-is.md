---
id: T1530
title: The accent color a person chooses is followed by our own apps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T07:16Z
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
