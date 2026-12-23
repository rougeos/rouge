---
id: T587
title: System values: the player family, for now playing
status: done
owner: system values agent
area: kit
created: 2026-12-23
updated: 2026-12-23T02:57Z
---

## Goal

The bar's now playing (T555) needs a real player's title, artist and state. The design on main (kit/docs/proposals/bar-center-piece.md) names the source: the players that announce themselves on the session bus by the freedesktop media player interface.

This task adds it as a family of system values (T570, D228), read by a TSX app through the same package and helper as the battery and the sound: no new way to read, no app's own Rust (D224).

A short design first, read by the coordinator before anything is built: which player is 'the' player when several run, what a person can do from the bar (play, pause, next, previous: a write each), what a sandboxed app may and may not learn of another app's player, and what the helper costs at rest.

## Done when

- [x] The short design, read by the coordinator: the player chosen among several, the writes, the limits for a sandboxed app, the cost at rest
- [x] The family: the current player's name, title, artist and state as one value, followed as they change and when players come and go; play, pause, next and previous as writes, refused in the player's words
- [x] Checks with a stand-in player on a private bus: no player, one, two, the active one ending, a player that never answers (bounded), a title of any length cut to a bound; 0 wakeups at rest
- [x] changes.md has it as New with an example controller; the apps' and the base system's coordinators are told what the image needs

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
- 2026-12-23T01:25Z A hosted run (51216247717) was started by a merge commit's push without [skip ci]. I cancelled it on the coordinator's word.
  - The family's first build on the remote: no warnings, 26 unit tests pass.
  - player.py passes 27 of 27 (job 20261223-011847-0fe9):
  - no bus, no address (the runtime folder's bus), no player, one, two, the last to start playing, the shown one ending;
  - writes: done, pressed on another player (superseded), refused in the player's words, what the player cannot do, in order behind a slow call;
  - a call and a read that are not answered (2.0 s);
  - text cut to 256 and cleaned;
  - a flood of 1000 changes held to 32 lines;
  - the cap;
  - 0 wakeups at rest (2 threads), 7.5 MB resident;
  - ends with its input.
- 2026-12-23T01:51Z checked: The short design, read by the coordinator: the player chosen among several, the writes, the limits for a sandboxed app, the cost at rest
- 2026-12-23T01:51Z checked: The family: the current player's name, title, artist and state as one value, followed as they change and when players come and go; play, pause, next and previous as writes, refused in the player's words
- 2026-12-23T01:51Z checked: Checks with a stand-in player on a private bus: no player, one, two, the active one ending, a player that never answers (bounded), a title of any length cut to a bound; 0 wakeups at rest
- 2026-12-23T01:51Z The family is ready for its run, on kit/t587-player 8e3be651 (every push [skip ci]):
  - Found by player.py at 2 CPUs: a change that reached the loop before an older read's answer was lost under it. Fixed: a player that speaks while it is being read is read once more after (b398e081).
  - After the fix (job 20261223-013738-7da7): player.py 26 of 26, fifteen times (ten at 2 CPUs, five at all CPUs). The flood gave 30 to 32 lines for 1000 changes in about 3 s. A held change showed in 101 to 112 ms.
  - The stage's run.sh: 83 PASS in 76 s. 26 unit tests pass, and the build has no warnings.
  - At rest: 2 threads, 0 wakeups. A fresh helper with two players: 5.6 MB resident, 2.4 MB anonymous.
  - The package: player.current, with a test; its README; the change note with the example controller useNowPlaying.
  - No hosted run yet: it waits for the coordinator's word.
- 2026-12-23T02:05Z Waiting for a remote slot since 01:54Z, first in the line for about 15 minutes (job 20261223-015428-794d): five rounds of player.py at 2 CPUs with the new case a-change-after-quiet-shows-at-once. The coordinator starts the hosted run on b333dabf after them.
- 2026-12-23T02:13Z Five rounds at 2 CPUs on the remote: 27 of 27 each. A change after a quiet moment shows in 0 to 1 ms. A change held right after a line shows in 105 to 111 ms. The head for the hosted run, which the coordinator starts, is b333dabf.
- 2026-12-23T02:13Z The coordinator, 2026-12-23: the player family is written and checked on the build machine by its agent: 27 of 27 cases in each of five rounds at 2 processors; a change after a quiet moment reaches the app in 0 to 1 ms, one that comes within 100 ms of the last is held to 105 to 111 ms and replaced by a later one; a player that does not answer is bounded at 2.0 s; 0 wakeups at rest. A fault found by that check and fixed: a change that came while its player was being read was lost. The hosted run on both architectures is started on b333dabf.
- 2026-12-23T02:54Z checked: changes.md has it as New with an example controller; the apps' and the base system's coordinators are told what the image needs
- 2026-12-23T02:54Z done
- 2026-12-23T02:57Z Landed by the coordinator as 61507078, on run 51225879831: both architectures green. The system stage gave 84 PASS in 2m01s on arm64 and 2m02s on x86_64.
  - My scratch is removed: the remote slots' and the worktree's build/t570. What remains is the coordinator's: telling the apps' and the base system's coordinators what the image needs, and a ruling on the stale system-stage line in kit/docs/ci.md.

## Result

Landed on main as 61507078 (one signed commit, 15 files).
An app can now read the media player the bar shows as a system value, player.current: its name, title, artist and state, and what it can do; and press play, pause, next and previous on it. The player shown is the last to start playing.
A press names the player it was made on, so one that lands after another player took its place touches nobody. Text from a player is cut and cleaned before an app draws it; at most 32 players are kept, a player that does not answer is left out after 2 s, and the value changes at most ten times a second.
Read by the coordinator: hosted run 51225879831 on b333dabf, both architectures green, the 27 player lines passing on each, 0 FAIL, no failed stage; and the helper's code, whole.
Cost at rest, by the agent: 0 wakeups, 2 threads, 5.6 MB resident.
Not on the image yet: it needs the helper there and a session bus the app can reach, as for the battery and the sound; the OS, Mac and apps coordinators are told.
