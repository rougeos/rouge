---
id: T712
title: An app that ended without its last moment, once in 63 runs
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T10:11Z
---

## Goal

Once in 63 runs, the canvas ended when its window was closed without having run its own closing code: its control socket stayed behind, and it took 506 ms where 40 to 65 are usual.

An app has a bounded last moment when its last window closes (T432): 200 ms. So either the app's thread was busy for longer than that, or the message that it is closing was lost. The first is a slow machine; the second would lose a person's last change.

## Done when

- [ ] The check prints what the app and the framework said about the closing, so that the next failure names its cause
- [ ] The cause is named from the code or from a repeat, and fixed if a closing can be lost

## Log

- 2026-12-23T10:11Z started
