---
id: T2721
title: Terminal: the control that draws a terminal in an app
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:19Z
---

## Goal

A control that shows a terminal inside an app: it draws the text, takes the keys, selects, copies and pastes. The Terminal app (T507) is built on it.

It is needed first for working on Rouge from an M1 MacBook Air that runs Rouge (the owner, 2026-12-29).

The control takes a stream of bytes and gives one back, with its size. Where the stream comes from, a development environment, is the base system's and the app's (T2354).

Which terminal engine is underneath is open (Q150; libghostty is one candidate). The first step is a short trial of the candidates with a lean, so that the owner can choose, behind an interface of our own that names none of them.

## Done when

- [ ] A trial compares the engines on arm64 with 16 KiB pages and on x86_64: license, size, speed with much output, what they draw wrong; and the owner has chosen
- [ ] Type, scroll back, select, copy and paste, resize, colors in light and dark, wide letters and accents, each checked
- [ ] A flood of output never holds up the window, and nothing a program prints can read or set the clipboard, or press a key, without the person
- [ ] The screen reader reads the lines
