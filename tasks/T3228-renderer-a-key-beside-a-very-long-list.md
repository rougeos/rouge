---
id: T3228
title: Renderer: a key beside a very long list paints for longer than before
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:42Z
---

## Goal

Found while moving to the renderer's January version (T3121).

With a list of 1,600 rows in the window, a key typed in a field beside it takes 4.0 ms instead of 3.1. All of it is in the painting, which goes from 0.6 to 1.6 ms. Measured in ten alternating rounds, arm64.

A frame has 16 ms, so nobody feels this today. It adds up in windows with more in them, and it costs battery with every key.

After T3121 is on main. It does not hold T3121 up.

## Done when

- [ ] What makes the paint longer is known, measured old against new in alternating rounds
- [ ] It is as fast as before, or the record says why not and what it would cost
- [ ] The lists' scrolling and the pictures are unchanged
