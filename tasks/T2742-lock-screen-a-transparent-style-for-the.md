---
id: T2742
title: Lock screen: a transparent style for the password field
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:32Z
waiting: the owner
preview: canvas kit/t2742-lock-field: Lock field: side by side
---

## Goal

The owner, 2026-12-29, of the first start of the M1 laptop: the input on the lock screen should use a different, transparent style ("this can have its own task").

A design round: the password field in a few transparent styles, empty, typed in, being checked and refused.

## Thread

- 2026-12-30T09:32Z agent, iteration 1: The password field in transparent styles, each over four backgrounds: the gold, a dark, a bright and a busy picture.
  - A: today's field
  - B: clear glass with a thin outline
  - C: a soft dark tint, no outline
  - D: the same material as the bar at the top right
  - E: only a line under the text
  - My pick is B. It lets the background through, and the text and the edge stay easy to see everywhere. C nearly disappears on a dark picture, D is almost white in the light appearance, and E can not be read on a busy picture.
  - The entries beside this one show each style empty, typed in, being checked and refused. B to E have no yellow ring around the field; today's has one.
  - Which one do you want, and should the yellow ring stay?

## Done when

- [ ] The owner has seen the field in options over dark, bright and busy backgrounds and chosen one
- [ ] The chosen one is in the real locked screen, at sign-in and in kit/design/lock-screen.md

## Log

- 2026-12-30T09:09Z Took over after the earlier agent was cut off. Found: four field looks and their canvas entries written, nothing committed or drawn. Finishing them.
- 2026-12-30T09:28Z Four transparent looks for the field are on the canvas beside today's (kit/t2742-lock-field, cd573ba22a): over the gold, a dark, a bright and a busy picture; empty, typed, checked, refused, with a hint and with more contrast. Contrast measured. With the coordinator for a first look.
- 2026-12-30T09:32Z preview: canvas kit/t2742-lock-field: Lock field: side by side
