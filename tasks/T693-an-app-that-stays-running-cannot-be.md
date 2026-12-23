---
id: T693
title: An app that stays running cannot be opened for two minutes after three starts in a minute
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T08:44Z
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
- 2026-12-23T08:44Z Begun on kit/t693-start-limit, from main. The coordinator's values are taken for a kept app, and no start limit for the others either.
  - A loop found while reading, in our own launcher: a start from a terminal asks the manager to start the unit every 200 ms for 10 s while nobody holds the name (bus.rs, through_unit). A start asked for does not wait the manager's restart delay. With no start limit, one command on an app that dies before it owns its name could start it up to fifty times. It will ask less and less often.
  - What a refused start costs is measured first (job 20261223-084400-8882), then QUIET_FOR is chosen from it.
