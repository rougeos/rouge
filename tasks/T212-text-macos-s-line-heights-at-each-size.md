---
id: T212
title: Text: macOS's line heights at each size, as a switch for the whole canvas
status: in-progress
owner: type scale agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:42Z
---

## Goal

The owner, 2026-12-18, after a table showing our text lines taller than macOS's at every size (12 on 16 against 15, 13 on 18 against 16, 14 on 20 against 17, 16 on 24 against about 20, 20 on 28 against about 24): "Could we match the macOS line heights at a same given font size?" The coordinator's proposal, since it changes nearly every screen the owner has reviewed: a switch for the whole canvas, like light and dark, between our line heights and macOS's, so that the owner can walk through the apps and the component pages in both before anything becomes the default. Text inputs and text areas take the font's own line already (T207).

## Done when

- [ ] macOS's line height measured for Inter at every size we use (the macOS test VM's AppKit, as T181 did for 12, 13 and 14), and the scale written down beside ours
- [ ] A switch in the canvas that flips all text between the two scales, live; fixed-height controls keep their height and their text does not go soft or move by a half pixel at scale 1; the list of what changes height
- [ ] The owner's choice; the chosen scale the default, in the tokens, the docs and D62

## Log

- 2026-12-18T22:42Z assigned: type scale agent
- 2026-12-18T22:42Z started
