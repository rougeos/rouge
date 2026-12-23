---
id: T825
title: Now playing: the app behind a player, not the name it claims
status: in-progress
owner: t194-overlays, after T719
area: kit
created: 2026-12-23
updated: 2026-12-23T15:26Z
---

## Goal

The bar says which app is playing, and an app cannot pass for another.

The base's rule (D408): whoever shows a player shows the app behind it, found from the process that owns the player's name on the bus, never the name the player gives itself. Today player.current passes on the player's own name. No screen on main uses it; the now playing pill (T555) does in two places.

## Done when

- [ ] player.current gives the app behind the player, as an app id and its installed name (T613), for a sandboxed app and for an app the system started in a unit of its own
- [ ] A player that is neither, such as a program started in a terminal, has no app name, and the pill shows the track without one
- [ ] The player's own name is not given to authors as an app's name; the package's README and changes.md say what changed
- [ ] A test with a player that claims another app's name

## Log

- 2026-12-23T13:48Z started
- 2026-12-23T13:52Z Written, not compiled yet: kit/t825-player-app at d9657396f, on top of T719.
  - The value has appId, the id of the app the player's process belongs to: a sandboxed app by its running instance's scope and facts, an app of the image by its own unit. Every other is null.
  - The player's own name is neither read nor passed on. The coordinator settled it: the id only, and the bar takes the words from apps.names (T613).
  - Checks written: both kinds of app, a program that takes another app's name, a unit that is not the image's, a sandbox whose facts name another app.
  - Next: its job on the build machine, after T719's.
- 2026-12-23T14:08Z First compile and the ordinary checks: a hosted run (arm64) of d9657396 started, as the coordinator now has first compiles done. T837's follows when this one has built.
- 2026-12-23T14:35Z First compile (hosted run 51351906819, arm64): it builds, and every check of the app behind a player passes: an app in its own unit, a sandboxed one, and nobody for a program that claims another app's name, a unit that is not the image's, a sandbox whose facts name another, no group, and the shipped program on a player that is no app.
  - The run's one failure is T719's check, corrected there and brought in here (a3d1c607, not pushed until the run's last part has ended).
- 2026-12-23T14:52Z Its code (d9657396) is with both outside readers, started by the coordinator, with T719 underneath. The corrected check of T719 is on the branch (a3d1c607).
- 2026-12-23T15:12Z Both outside readers have answered. Every finding is judged and told to the coordinator.
  - Most are right, and most have one cause: what a player says in its signals is merged into what it answers.
  - The repair is a simpler reader, not a patch for each: a signal only marks its player as to be read, and a player's state is one whole answer. What waits is in one bounded table.
  - Being written now on the branch; the T837 branch follows it.
- 2026-12-23T15:26Z The new reader is written and pushed as a5c861ab1; its first compile is hosted run 51368654324.
  - A player's state is its last whole answer. What a player says only has it read again, by one table that is bounded.
  - Checks added for the coordinator's three points: the last to start by its word and not its answer; one more read for what is said during a read; one player's change among 31 that speak without end, with the helper's memory measured.
  - Not compiled or run anywhere before this run.
