---
id: T693
title: An app that stays running cannot be opened for two minutes after three starts in a minute
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T08:42Z
---

## Goal

Opening an app that stays running (Files today) always works, however often it was started before.

Seen on the lab PC on 2026-12-23, on main's image d2087c0bd: Files' unit allows three starts in 60 seconds (StartLimitBurst=3, StartLimitIntervalSec=60, written by kit-react service-files), and systemd counts every start, clean ones too. The fourth is refused with 'start-limit-hit'. The bus is not told, so it holds the call until its own limit of 120 seconds, and every click in that time hangs with it.

A person gets there by quitting and opening Files four times in a minute, or after three crashes in a minute.

## Done when

- [ ] Ten starts of Files in a row after clean stops all open a window, with no wait
- [ ] A click right after a crash is answered, also after many crashes
- [ ] An app that crashes at every start is started again more and more slowly, never in a tight loop
- [ ] bus.rs (QUIET_FOR), opens.md, app-lifetime.md and the unit writer's test say what holds now

## Log

- 2026-12-23T08:42Z assigned: t486-app-lifetime
- 2026-12-23T08:42Z started
