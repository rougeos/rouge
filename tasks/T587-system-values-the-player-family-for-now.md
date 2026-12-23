---
id: T587
title: System values: the player family, for now playing
status: queued
owner: system values agent
area: kit
created: 2026-12-23
updated: 2026-12-23T00:20Z
---

## Goal

The bar's now playing (T555) needs a real player's title, artist and state. The design on main (kit/docs/proposals/bar-center-piece.md) names the source: the players that announce themselves on the session bus by the freedesktop media player interface.

This task adds it as a family of system values (T570, D228), read by a TSX app through the same package and helper as the battery and the sound: no new way to read, no app's own Rust (D224).

A short design first, read by the coordinator before anything is built: which player is 'the' player when several run, what a person can do from the bar (play, pause, next, previous: a write each), what a sandboxed app may and may not learn of another app's player, and what the helper costs at rest.

## Done when

- [ ] The short design, read by the coordinator: the player chosen among several, the writes, the limits for a sandboxed app, the cost at rest
- [ ] The family: the current player's name, title, artist and state as one value, followed as they change and when players come and go; play, pause, next and previous as writes, refused in the player's words
- [ ] Checks with a stand-in player on a private bus: no player, one, two, the active one ending, a player that never answers (bounded), a title of any length cut to a bound; 0 wakeups at rest
- [ ] changes.md has it as New with an example controller; the apps' and the base system's coordinators are told what the image needs
