---
id: T2951
title: Keep an environment’s color when reopening Settings and Terminal
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T12:19Z
parent: T2726
---

## Goal

An environment needs the same color in Settings and Terminal. A new environment gets a random color that its owner can edit. The name can change. A linked app can use the color on its icon too.

Owner in T2726, December 31, 2026

“Give them a random color each that we will also show in the terminal app. Add the possibility to edit the color.
(Same terminal icon, with a color. This way we can show the color on the linked app icons too).”

Agree with Kit and Apps where to keep this choice per environment and how to read and change it. Include the first Development environment and ones created before this change. A cosmetic edit should leave running programs and folder access alone.

## Done when

- [ ] Describe the shared value and how it reaches Settings and Terminal. Agree with Apps and Kit on handling an absent or unknown color.
- [ ] Check the first environment, a second one, a color change, a rename and a restart. Running sessions and permissions stay as they were.

## Log

- 2026-12-31T12:19Z started
- 2026-12-31T12:19Z Proposed to Apps and Kit: the environment keeps one word for its color, of eight (red, orange, yellow, green, teal, blue, purple, pink). The desktop has the shade for light and dark.
  - A new environment gets a random one that no other of the person's has. Settings changes it with a call of its own, which touches nothing that runs.
  - An environment made before this has a color worked out from its number, always the same.
  - It is built with the list of images (T2937), in the same change.
