---
id: T2721
title: Terminal: the control that draws a terminal in an app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:54Z
priority: high
---

## Goal

A control that shows a terminal inside an app: it draws the text, takes the keys, selects, copies and pastes. The Terminal app (T507) is built on it.

It is needed first for working on Rouge from an M1 MacBook Air that runs Rouge (the owner, 2026-12-29).

The control takes a stream of bytes and gives one back, with its size. Where the stream comes from, a development environment, is the base system's and the app's (T2354).

Which terminal engine is underneath is open (Q150; libghostty is one candidate). The first step is a short trial of the candidates with a lean, so that the owner can choose, behind an interface of our own that names none of them.

## Done when

- [ ] A trial compares the engines on arm64 with 16 KiB pages and on x86_64: license, size, speed with much output, what they draw wrong; and the owner has chosen
- [ ] Type, scroll back, select, copy and paste, resize, colors in light and dark, wide letters and accents, each checked
- [ ] A flood of output never holds up the window, and a program may set the clipboard but never read it (D435), and nothing that it prints can press a key
- [ ] The screen reader reads the lines

## Log

- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z The base's side, from image 31 on: Terminal gets one socket of its own, com.rougeos.Environments (os/services/environments, specs/43 sections 4 and 6).
  - Attach carries the bytes both ways on one connection: first the repeated history and a mark where it ends, then output, input, the size, and the end with its reason.
  - A session goes on without a window. A stand-in client in the service's tests speaks the whole protocol, for a trial.
  - So the control must take a long history at once without holding up its window.
- 2026-12-30T04:22Z A correction from the base: in image 31 only programs outside a sandbox reach the service; the installed Terminal gets it with T2722, for image 32.
  - Between the size in force and the end of the repeated history, the control draws only and answers nothing: a question in the old output must not be answered again.
  - A stream that stops without an end means "not known": attach again.
- 2026-12-30T04:54Z started
