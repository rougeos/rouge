---
id: T212
title: Text: macOS's line heights at each size, as a switch for the whole canvas
status: in-progress
owner: type scale agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:45Z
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
- 2026-12-18T22:45Z Measured in the macOS test VM (macOS 27.0.1, scale 1). The probe is kit/tests/bench/appkit/lines.swift, run in ~/rouge-test/t212 in its own rex session, type-scale. It reads four values for each font and size: NSLayoutManager's defaultLineHeight, the baseline pitch of a three-line TextKit 2 NSTextView, the first line fragment's height, and an NSTextField cell's height. All four agree to the point, except the system font's field at 11/16/20, which is 1 pt taller. Inter (the variable file, sha 4989b125) gives size/line: 10/12, 11/14, 12/15, 13/16, 14/17, 15/19, 16/20, 18/21, 20/24, 24/29, 28/34, 36/44. That is round(ascender) + round(descender) in every case (for example 18: 17.44 -> 17, 4.34 -> 4, 21). Fira Code 6.2 (sha 04149681) gives 11/13, 12/15, 13/16, 14/17. The system monospace gives 11/13, 12/15, 13/16, 14/17. So ours against macOS: 12/16 vs 15, 13/18 vs 16, 14/20 vs 17, 16/24 vs 20, 18/28 vs 21, 20/28 vs 24, code 12/18 vs 15 and 13/20 vs 16. Sizes in use, from a search of the library and the apps: tokens xs/sm/base/lg/xl (13/14/16/18/20) and code-xs/sm (12/13), the control scale's 12/16, 13/18 and 14/20, and arbitrary sizes text-[11px], [12px] with leading-4, [13px], [15px] and text-4xl (36), plus 11/14 in the Messages prototype.
