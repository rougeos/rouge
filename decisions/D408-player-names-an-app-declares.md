---
id: D408
title: A media app may use the player names its own package declares
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D190]
specs:
  - specs/03-app-model.md
---

# D408: The names a media player publishes its controls under

A music or video app may publish its media controls under the player names its own package declares, and under no other. The desktop shows the app that is really behind a player.

**Status:** decided on 2026-12-23 by the owner, answering task T680 (the first of three options).

## Context

On Linux an app offers its media controls (what is playing, play, pause, next) on the session bus, under a name that begins with `org.mpris.MediaPlayer2.`. "Now playing" and the media keys look for those names.

Our rules for sandboxed apps start from "block everything" (D184). They let an app use only the player name made from its own id. A review of those rules had found that with a line for every player's name, one app could take another player's.

Many real players use an older, shorter name: `org.mpris.MediaPlayer2.spotify`, `…firefox.*`, `…chromium.*`, `…vlc`, `…mpv`. In the metadata of the 4,224 apps on Flathub, 126 ask for a name outside their id. Tried on a PC with our image, with Firefox, Chromium and mpv playing: the desktop saw no player at all.

## The options

1. An app gets the player names its own package declares, and no other. The desktop shows the real app behind a player.
2. A list in the OS ties each known name to one app.
3. Keep the rule. About 126 apps stay invisible to the media controls.

## Why

The owner took the first option, as recommended, and gave no further reason. The reasons given with the recommendation were:

- The players people use work at once, with no list to keep.
- A false name gains little when the desktop shows the app behind it.
- The second option gives more protection, but a new player with a short name would wait for an OS update.

## What it means

- One line in the image's list of permissions covers the player names. An app still has to declare a name in its package to use it.
- An app may declare a family of names (`org.mpris.MediaPlayer2.firefox.*`), as browsers do, with one name for each window or process.
- An app that asks for every player's name at once gets none by it. Two apps on Flathub ask for that. On this bus, the right to own a name includes the right to call the app that holds it, so such an app could read and control every player. This limit is the coordinator's reading of "the names its package declares".
- Whoever shows a player (now playing, the media keys, the lock screen) finds the app from the process behind the name, and shows that app's name and icon.

## What it costs, and what is accepted

- An app that declares another player's name and starts first keeps the real one out of the media controls for as long as it runs. This was said in the question.
- While the real player holds its name, an app that declared the same name can read what it plays and control it. This follows from how the bus grants names, and was not said in the question.

## Links

- [os/docs/flatpak-ceiling.md](../os/docs/flatpak-ceiling.md), the list and its rules.
- [D184](D184-app-permissions-start-from-block-everything.md) and [D190](D190-app-permissions-first-rulings.md), the permissions of apps.
- Task T680.
