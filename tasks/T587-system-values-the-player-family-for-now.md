---
id: T587
title: System values: the player family, for now playing
status: in-progress
owner: system values agent
area: kit
created: 2026-12-23
updated: 2026-12-23T00:32Z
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

## Log

- 2026-12-23T00:29Z started
- 2026-12-23T00:30Z The short design sent to the coordinator, for reading before any code:
  - A third family of the same helper, on the session bus with zbus; no new crate.
  - One source, player.current: name, title, artist, state and the four Can* flags. The title, artist and name are cut to a bound.
  - The player shown is the last to start playing, as the bar's proposal says. At most 32 players are kept, and the value is unknown past that.
  - Four writes (play, pause, next, previous), sent only to the player shown, each bounded at 2 s.
  - A sandboxed app learns nothing beyond what its own bus gives it.
  - The cost at rest is expected to be like the power family's.
  - Position and artwork are left for the bar's step 3.
- 2026-12-23T00:32Z The coordinator, 2026-12-23: the agent's short design read and agreed. One value, the player that most recently started playing (name, title, artist, state, and what it can do), followed by two filtered matches on the session bus, each read and write bounded at 2 s; four writes to the player shown only; at most 32 players; nothing learned by a sandboxed app beyond what its own bus connection gives it.
  - Added by the coordinator: a write names the player it was pressed on by an id the helper counts, and is refused when that player is no longer the one shown; control characters are taken out of a player's text; lines to the app are held to a stated rate; skips are counted.
  - Out of this step: the position and the artwork.
