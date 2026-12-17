---
id: T048
title: Text caret: the accent color, and the height macOS draws
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T05:20Z
parent: T030
---

## Goal

The owner (T030, 2026-12-16) chose the accent color for the caret and wrote: "Let's match macos for the behavior, and let's also match macOS for height. Or caret might be a little too tall right now." Today the caret is the text color over the whole line box (--caret-extent: 1). Measure again on the macOS test VM what height and vertical position AppKit gives the caret for the same font and size as each of our field sizes (against the text's ascent and descent, not a line box), and match it; the caret's ink becomes the accent. Whether it fades in on focus is asked again on T030; build nothing for that until it is answered.

## Done when

- [ ] Measured on the macOS test VM: caret height and offset for our field text at each control size, written in kit/docs/caret.md.
- [ ] Ours matches within half a point at 1x and 2x, in fields of every size and in a text area; the caret is the accent in both appearances; pictures looked at.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:49Z the owner's second answer on T030: the caret appears at once on focus ("Are you sure macOS fades the first appear on focus? That's not what it looks like to me."). Measure the first appearance on focus again on recorded frames in the test VM and correct kit/docs/caret.md if the 250 ms fade was wrong; if ours fades in on focus today, remove that
- 2026-12-17T05:11Z started
- 2026-12-17T05:20Z Measured in the macOS test VM (macOS 27.0.1, tests/bench/appkit/caret.swift): AppKit's caret is a 2 pt bar as tall as the text's own line, not a taller line box. NSTextField with Inter at 12, 13 and 14 pt: 15, 16 and 17 pt tall, from 12/13/14 pt above the baseline to 3 pt below (round(ascender) above, round(descender) below); system font the same. NSTextView at the natural line height: 13 above, 3 below; only when the paragraph sets an 18 pt line height does it span all 18 (15 above, 3 below). Its layers drawn at 1x and 2x give the same geometry in whole points. Ours spans the whole line box (18 pt for 13 pt text): the 2 pt too tall the owner saw. Plan: the caret token becomes the font's ascender to descender (1.21em for Inter), centred on the line box, ink the accent; a picture check per field size and the text area at scale 1 and 2.
