---
id: T3197
title: Touchpad 5c: taps, clicks, palms, thumbs and typing
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:08Z
parent: T3194
---

## Goal

The library tells what a person means from what only touches the pad.

- Clicks, taps, tap and drag, by the settings there are today
- A palm or a resting thumb is left out, by its size, its place and how it moves
- While somebody types, and with the lid closed, the pad does nothing

Follows the library's core. Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.1 and 6.3.

## Done when

- [ ] Clicks by the number of fingers, taps with one, two and three, and tap and drag follow today's settings, by traces
- [ ] A palm that rests and a thumb that holds the button move nothing and click nothing, by traces
- [ ] Typing and a closed lid keep the pad still, and a stroke begun after typing works at once

## Log

- 2027-01-02T08:05Z started
- 2027-01-02T08:05Z Read the core and the brief. Order of the work: clicks, taps and tap and drag, palms and thumbs, typing and the lid; a commit each, each rule's check seen to fail first.
- 2027-01-02T08:08Z Design settled before writing. Clicks: a pressed pad only drags, by the finger that went farthest. Taps: at the lift; a touch that stops a glide does not click. Contacts: a palm the pad marks or sizes is out for good; one begun at a side edge, low by a resting thumb, or while typing is held back and comes back if it moves. Typing needs the compositor to say whether a key types text.
