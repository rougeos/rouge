---
id: T1540
title: Start-up: what a person sees when the computer cannot start
status: in-progress
owner: t054-fallback
area: os
created: 2026-12-25
updated: 2026-12-25T09:33Z
parent: T054
---

## Goal

When a computer cannot start, or its sign-in screen cannot come up, a person sees what happened in plain words and what to do next. Today they would see a loop of restarts, a black screen, or a login prompt for an account that nobody can use.

Three moments are looked at together, since a person cannot tell them apart:
- every version on the disk fails to start;
- the system starts, but something it needs is broken, so that it stops in systemd's emergency mode;
- the system runs, but the sign-in screen never comes up.

It is settled before the sign-in screen goes into the product image (T1306).

## Done when

- [ ] A design with the words on each screen, short enough for the owner to judge in a minute
- [ ] For each moment: what draws the screen, what it depends on, and how it is reached on purpose in a test
- [ ] The owner's answer on the words and the choices is recorded

## Log

- 2026-12-25T09:30Z started
- 2026-12-25T09:32Z design written: every failed start counted and restarted, one signed screen when no version has a try left; read systemd's loader, emergency and bsod paths; no code. Three questions for the owner drafted
- 2026-12-25T09:33Z The design is read. One screen for all three moments is accepted, with its words as the proposal to the owner.
  - One part is changed: a healthy start writes nothing. A version is counted only after a start of it has failed.
  - A slow start is not a failed one: the sign-in screen gets several attempts and two minutes before a restart.
