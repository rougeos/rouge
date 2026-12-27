---
id: T2133
title: Cosmos — Keep a Favorite with its own profile after the web engine stops
status: in-progress
owner: apps-cosmos-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T16:42Z
parent: T503
---

## Goal

Kit T2054 puts web pages in a separate process. Check the first window against the proposed crash and reload behavior with generated events and two profiles.

Follow a link from a Favorite, switch profiles and change the layout as the engine stops. Keep the choice between a shortcut, a persistent tab and an ordinary bookmark open.

## Done when

- [ ] Trace which tab, saved address and committed page survive. Try a late event and a close before a requested reload. No old event should change the other profile.
- [ ] Supply a replay and the smallest missing Kit behavior, if any. Separate simulated evidence from checks that need the real engine and mark open choices.

## Log

- 2026-12-27T16:42Z started: Compare the current Kit proposal with the Journal detour. Use a two-profile simulation to isolate explicit Reload, a close and late callbacks after an engine stop.
