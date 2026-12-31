---
id: T680
title: Media controls: the names real players publish under are refused
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-28T11:19Z
blocked: The base's part is done. Left is to see the players in the menu bar itself, with the artwork: that piece of the desktop is T677.
---

## Goal

Now playing and the media keys see the players people use.

On our image an app may only publish its media controls under its own id. Spotify, Firefox, Chrome, Chromium, VLC and mpv publish under an older name (org.mpris.MediaPlayer2.spotify and so on), which our Flatpak rules refuse. 126 apps on Flathub do so. The desktop then sees no player at all.

The rule came from a review (T277, point M2): with a rule for every name, one app took another player's name.

## Choice

Which names may a music or video app publish its controls under?

Today "now playing" and the media keys would not see Spotify, Firefox, Chrome, VLC or mpv. I tried Firefox, Chromium and mpv on the lab PC: the desktop sees none of them. They use an older style of name (just "spotify", for example), and our rules only allow a name made from the app's own id.

The rule is there for a reason: with every name open, one app could call itself Spotify.

- a) An app gets the player names its own package declares, and no other. The desktop shows the app that is really behind a player, so a fake Spotify is shown as what it is. What stays possible: an app that declares Spotify's name and starts first keeps the real one out of the controls.

- b) A list in the OS ties each known name to one app. Nobody can take Spotify's name. The list has to be kept up to date, and a new player with an old-style name waits for an OS update.

- c) Keep today's rule. About 126 apps on Flathub stay invisible to the controls.

I recommend a): these players work at once, and showing the real app takes away most of what a false name could gain.

1. a) The names its package declares, with the real app shown (Recommended)
2. b) A list in the OS, one app per name
3. c) Keep today's rule

## Answer

- 2026-12-23T11:26Z option 1: a) The names its package declares, with the real app shown (Recommended)

## Done when

- [x] The owner has ruled on which player names an app may use
- [x] The ruling is in the image's list and its decision record, with a test: a player is seen under its declared name, and an app cannot take a name it did not declare
- [ ] Firefox, Chromium and mpv are seen by the desktop on the lab PC, with their artwork

## Log

- 2026-12-23T07:33Z Coordinator: tried on the lab PC (1.20261223.3401) with Firefox 162, Chromium and mpv 0.42 from Flathub, playing, sound muted
  - Under today's rules: no player on the session bus
  - With the declared name allowed for the test: all three appear, with title and artist
  - Names asked for, read from Flathub: Spotify, Firefox, Chromium, Chrome, VLC, mpv and Strawberry use one outside their id; Amberol, Shortwave and GNOME Music use their id and work today
  - The desktop can tell which app is behind a name: the connection's process is in app-flatpak-<id>-<n>.scope
- 2026-12-23T07:33Z asked: Which names may a music or video app publish its controls under? Today "now playing" and the media keys would not see Spotify, Firefox, Chrome, VLC or mpv. I tried Firefox, Chromium and mpv on the lab PC: the desktop sees none of them. They use an older style of name (just "spotify", for example), and our rules only allow a name made from the app's own id. The rule is there for a reason: with every name open, one app could call itself Spotify. - a) An app gets the player names its own package declares, and no other. The desktop shows the app that is really behind a player, so a fake Spotify is shown as what it is. What stays possible: an app that declares Spotify's name and starts first keeps the real one out of the controls. - b) A list in the OS ties each known name to one app. Nobody can take Spotify's name. The list has to be kept up to date, and a new player with an old-style name waits for an OS update. - c) Keep today's rule. About 126 apps on Flathub stay invisible to the controls. I recommend a): these players work at once, and showing the real app takes away most of what a false name could gain. (1: a) The names its package declares, with the real app shown (Recommended); 2: b) A list in the OS, one app per name; 3: c) Keep today's rule)
- 2026-12-23T11:26Z answered: option 1 (a) The names its package declares, with the real app shown (Recommended))
- 2026-12-23T11:29Z Coordinator: the owner's answer is D408. Built on base/player-names (0d5f558b1), which also holds base/scope-and-entries; its full run is on.
  - An app owns the player names its package declares, one name or a family of them.
  - An app that asks for every player's name at once gets none by it (2 of Flathub's 4,224 apps ask): owning a name also lets it read and control whoever holds it.
  - The desktop's part: show the app from the process behind the name
- 2026-12-23T11:29Z checked: The owner has ruled on which player names an app may use
- 2026-12-23T12:13Z checked: The owner has ruled on which player names an app may use
- 2026-12-23T12:51Z checked: The ruling is in the image's list and its decision record, with a test: a player is seen under its declared name, and an app cannot take a name it did not declare
- 2026-12-23T12:51Z Coordinator: landed on main in 5f90945bc (D408). Left: Firefox, Chromium and mpv seen by the desktop on the lab PC with their artwork, once main's development image holds it
- 2026-12-23T15:51Z Seen on the lab PC with main's image 1.20261223.3786: Firefox, Chromium and mpv from Flathub, playing at the same time, each on the bus under its own name, with title, artist, album and a cover.
  - Each gives its cover in another way: mpv inside the message itself, Chromium as a file in its sandbox's /tmp, Firefox as a file in its data folder, ~/apps/org.mozilla.firefox/data. The desktop's picture reader looks in all three places (read in its source, not run here).
  - Two of the three do not name their app id as their desktop entry ("firefox", "mpv"), so the app has to come from the process behind the name, as D408 says.
  - Left: the same three in the menu bar itself, when the image has the reader (T882).
- 2026-12-26T02:46Z blocked: The base's part is done: the three players are on the bus under their own names, with title, artist and cover. What is left is to see them in the menu bar itself, which waits for that piece of the desktop (T555, T677).
- 2026-12-28T11:19Z blocked: The base's part is done. Left is to see the players in the menu bar itself, with the artwork: that piece of the desktop is T677.
