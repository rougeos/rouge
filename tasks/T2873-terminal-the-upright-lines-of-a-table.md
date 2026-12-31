---
id: T2873
title: Terminal: the upright lines of a table join from one row to the next
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T05:52Z
---

## Goal

A table drawn by a program in Terminal has unbroken lines.

Today the lines come from the font's own characters, and a row is 1.35 times the text's size, taller than those characters. In the pictures for T2870 the upright lines break or overlap slightly between rows with most fonts, Fira Code included.

The likely repair is for the terminal control to draw these characters itself, to the edges of each cell, instead of taking them from the font.

## Done when

- [ ] Box characters and block characters meet between rows and columns with no gap and no darker overlap, at every size and scale the terminal offers, light and dark
- [ ] It holds for whichever monospace font the owner chooses (T2870), and for text that is copied, selected or under the cursor
- [ ] A picture check covers it, red without the change
