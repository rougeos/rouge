---
id: T837
title: Now playing: go to a place in the song from the bar
status: in-progress
owner: t194-overlays, after T719
area: kit
created: 2026-12-23
updated: 2026-12-23T13:54Z
---

## Goal

A click or a drag on the now playing panel's progress bar moves the song to that place, on the running desktop.

The owner, on T555's thread, 2026-12-23: "Why can't I click the progress bar to adavance the song?"

The line takes the press in the canvas since T555's iteration 3. On the running desktop it can't yet: the system's player source (player.current) gives the position but has no way to ask for another.

It goes on top of T719, which changes the same files.

## Done when

- [ ] player.current says whether the player can go to a place in its track (canSeek), false for a stream or a player that does not say its length
- [ ] The package has a write that asks for a place in seconds, for the player and the song it was pressed on: a press on a song that has gone moves nothing
- [ ] The bar's line takes a press and a drag where canSeek is true, and only shows the position where it is false
- [ ] Checks with the stand-in player: a seek, one past the end, one on a song that has changed, a player that refuses or does not answer
- [ ] The package's README, the helper's README and changes.md say it

## Log

- 2026-12-23T13:52Z started
- 2026-12-23T13:54Z Written, not compiled yet: kit/t837-seek, on top of T825 and T719.
  - The value says canSeek; the write names the player, the song and the seconds. The player is given its own id of the track, so a late one moves nothing in the next song.
  - Checks written: done and read back, past the end, another song or player, several waiting, one it cannot do, refused, not answered.
  - Next: its job on the build machine after T825's, then the bar's line on T555's branch.
