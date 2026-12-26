---
id: T825
title: Now playing: the app behind a player, not the name it claims
status: done
owner: t194-overlays, after T719
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

The bar says which app is playing, and an app cannot pass for another.

The base's rule (D408): whoever shows a player shows the app behind it, found from the process that owns the player's name on the bus, never the name the player gives itself. Today player.current passes on the player's own name. No screen on main uses it; the now playing pill (T555) does in two places.

## Done when

- [x] player.current gives the app behind the player, as an app id and its installed name (T613), for a sandboxed app and for an app the system started in a unit of its own
- [x] A player that is neither, such as a program started in a terminal, has no app name, and the pill shows the track without one
- [x] The player's own name is not given to authors as an app's name; the package's README and changes.md say what changed
- [x] A test with a player that claims another app's name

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
- 2026-12-23T15:42Z The hosted run on the rewrite (51368654324) is still going. Meanwhile the checks got their last changes, not pushed: a helper that does not end with its input is reported, its words are printed at the end, and a helper started among 31 players that speak without end must have its first value in 2 s.
- 2026-12-23T15:52Z Three real players on the lab PC (Firefox, Chromium, mpv, from T680), read against the player code: their covers' addresses, their names and a looping sound's endless length are all handled as the code stands.
  - Open: Chromium runs two scopes for one app. Whether the one that holds the player's proxy also has the instance's facts and its process is asked of the OS coordinator; if not, its player is shown with no app.
- 2026-12-23T15:53Z Chromium's two scopes are settled, read by the OS coordinator on the lab PC with Chromium playing: the scope with the player's proxy has the instance's facts and its process, so the app is believed and its cover opened. The second scope is the browser's own sandboxed parts and has no proxy.
  - Nothing changes in the code; the fact goes into the artwork note with the next commit.
- 2026-12-23T15:55Z The first hosted run of the rewrite (51368654324): it compiles, its 53 unit tests and the artwork checks pass, and the player checks fail from the first player on.
  - The cause: the helper took a stream that had ended for the bus's end, and quit without a word. Its three streams of signals are joined from the first of them now, not from an empty one.
  - Main is merged in, with the power family as the joint tree has it. The player and artwork checks run alone on a hosted runner first (a trial of a few minutes); the full run follows when they pass.
- 2026-12-23T16:10Z The rewritten reader passes its own checks in a short hosted job (gh-51376461944, on bb3dd8c08, arm64): 53 unit tests, 78 player and 116 artwork checks.
  - One player's change among 31 that speak without end is shown after 1 to 2 ms, in two runs. The check's bound is 0.2 s now, twice the 100 ms that a change can be held by design; it was 1 s.
  - The full hosted run 51377872309 is started on 7227e1641, and the breaks of the code on purpose beside it.
- 2026-12-23T16:26Z The helper's memory under a flood, measured on the build machine in two runs: a minute of 31 players that speak without end, then 30 seconds of six at full speed. It grows by 12 kB at most and stays there.
  - The check had failed once there, by 2 MB: that is one huge page the kernel may give at once. The bound is corrected with that reason, not the code.
  - Two breaks on purpose are caught on the build machine; eleven more and the full hosted run 51377872309 are still going.
- 2026-12-23T16:36Z The full hosted run 51377872309 on 7227e1641 is green on every arm64 job.
  - The head is 43c7a0733 and is with the coordinator for reading, with an answer to each finding of the two outside readers. What it has over the run is two corrected checks and the README; those checks passed in T837's hosted job.
  - Players at full speed, 66,500 changes a second in all: another player's change is shown after 4 to 9 ms.
  - Still to come: eleven breaks on purpose on a hosted runner; x86_64; one outside reader on the coordinator's word.
- 2026-12-23T16:39Z Of the 13 breaks on purpose, 12 are caught by the check named for each.
  - Not caught: a start that does not empty the signal queues it already follows. No check had enough signals at that moment. One is added, a start among three players at full speed, and runs now with and without the break.
- 2026-12-23T16:46Z The coordinator read the code whole and asked for one thing and one answer; both are written, not compiled yet.
  - An answer or a signal of more than 2 MB is not opened, and a player that answers so is left out until it goes. The largest picture taken inside a message is 1.4 MB as text, so the bound is above it. A check has a player that says 20 MB.
  - A player's state is taken from its own interface alone.
  - One outside reader reads the head before this; the push waits for its answer.
- 2026-12-23T16:51Z All 13 breaks on purpose are caught now, each by the check named for it.
  - The last one: a helper that starts among three players at full speed has its first value in under 0.1 s. Without the part that empties the queues at the start it had none in 5 s, five times of five (hosted job gh-51384231490, arm64).
  - Waiting for the outside reader's answer on 951676ff4. One commit is ready behind it, not compiled: the bound on what is opened of a player.
- 2026-12-23T17:01Z The second reading's findings are repaired, each with a check, and main's batch is merged in: the start, the order in which players start, lists the bus does not give, writes while nothing is known, a song that does not wait for its app, and a limit on the artwork's own read.
  - Three checks that could pass without proving their point are mended. It is compiled and checked on a hosted runner now.
- 2026-12-23T17:44Z The player reader's repairs, each taken out in turn on a hosted runner: 10 of 11 are seen by a check; the whole passes three times (unit tests, 93 player checks).
  - Not seen: the end of the bus before its first list. The list's own failure came first, so that check passed either way.
  - A unit test that does not depend on the order is pushed (6eb269b48); its run is under way.
- 2026-12-23T17:52Z The end of the bus before its first list is proven by the new unit test (6eb269b48): with that repair taken out the test fails, and with the other half taken out the end-to-end check fails.
  - All 11 repairs are now seen by a check. Unit tests and 93 player checks pass on a hosted runner (arm64). Ready for the coordinator's tree.
- 2026-12-23T19:34Z checked: player.current gives the app behind the player, as an app id and its installed name (T613), for a sandboxed app and for an app the system started in a unit of its own
- 2026-12-23T19:34Z checked: A player that is neither, such as a program started in a terminal, has no app name, and the pill shows the track without one
- 2026-12-23T19:34Z checked: The player's own name is not given to authors as an app's name; the package's README and changes.md say what changed
- 2026-12-23T19:34Z checked: A test with a player that claims another app's name
- 2026-12-23T19:34Z done
- 2026-12-23T19:34Z Its use in the bar comes with the owner's round on now playing (T555).

## Result

On main in 4921f867b: the app behind a player is found from its process, not from what the player says. Read by both outside readers; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
