---
id: T2951
title: Keep an environment’s color when reopening Settings and Terminal
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T02:30Z
parent: T2726
---

## Goal

An environment needs the same color in Settings and Terminal. A new environment gets a random color that its owner can edit. The name can change. A linked app can use the color on its icon too.

Owner in T2726, December 31, 2026

“Give them a random color each that we will also show in the terminal app. Add the possibility to edit the color.
(Same terminal icon, with a color. This way we can show the color on the linked app icons too).”

Agree with Kit and Apps where to keep this choice per environment and how to read and change it. Include the first Development environment and ones created before this change. A cosmetic edit should leave running programs and folder access alone.

## Done when

- [x] Describe the shared value and how it reaches Settings and Terminal. Agree with Apps and Kit on handling an absent or unknown color.
- [ ] Check the first environment, a second one, a color change, a rename and a restart. Running sessions and permissions stay as they were.

## Log

- 2026-12-31T12:19Z started
- 2026-12-31T12:19Z Proposed to Apps and Kit: the environment keeps one word for its color, of eight (red, orange, yellow, green, teal, blue, purple, pink). The desktop has the shade for light and dark.
  - A new environment gets a random one that no other of the person's has. Settings changes it with a call of its own, which touches nothing that runs.
  - An environment made before this has a color worked out from its number, always the same.
  - It is built with the list of images (T2937), in the same change.
- 2026-12-31T12:28Z started
- 2026-12-31T12:45Z The service's part is committed locally: color in List, SetColor, a free color for a new one, one worked out from the id for an old record. Unit tests and the environments test row pass on arm64. Terminal and the linked apps' icons are still to build.
- 2026-12-31T12:46Z Built and read by the coordinator. It goes into image 37. Tried on arm64 with real downloads: Debian 13, Ubuntu 26.04 and Fedora 45. Not yet run on x86_64 or in an image; both come with 37's build.
- 2026-12-31T13:09Z Apps reports that the owner approved the design with the eight colors in T2726 (12:59Z). They are the ones that are built, so nothing changes here. It goes into image 37.
- 2026-12-31T13:09Z checked: Describe the shared value and how it reaches Settings and Terminal. Agree with Apps and Kit on handling an absent or unknown color.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
