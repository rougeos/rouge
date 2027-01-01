---
id: T3102
title: Flatpak: align sandbox user-dirs.dirs with per-folder grants (0012 vs 0023)
status: in-progress
owner: agent-folders-told
area: os
created: 2027-01-01
updated: 2027-01-01T19:30Z
parent: T2882
---

## Goal

Fix the mismatch between Flatpak patches 0012 (user-dirs.dirs) and 0023 (per-folder grants) where sandboxed apps granted xdg-videos, xdg-music, xdg-pictures, or xdg-desktop still see XDG_*_DIR="$HOME/files" (the empty read-only tmpfs wrapper) instead of "$HOME/files/Videos" (etc.).

Reported by flatpak-coordinator (2027-01-01):
- os/accounts writes ~/config/xdg/config/user-dirs.dirs with XDG_VIDEOS_DIR, XDG_MUSIC_DIR, XDG_PICTURES_DIR, XDG_DESKTOP_DIR all pointing to "$HOME/files" (D407).
- Patch 0023 maps xdg-videos -> ~/files/Videos (and Music/Pictures/Desktop similarly) and wraps ~/files in an empty read-only tmpfs around individually granted subfolders.
- Patch 0012 still mounts the host user-dirs.dirs verbatim into the sandbox. Even after a user creates ~/files/Videos (or once T2882 auto-creates it at grant time), apps querying XDG_VIDEOS_DIR (e.g. OBS Studio, Isocast, Shutter Encoder, Shortwave, Meld, Metrolist, Sonora, gThumb, LightCraft) are told their Videos folder is "$HOME/files" — which is the empty read-only tmpfs, so saves fail unless the user manually navigates into ~/files/Videos.

Ensure that when a sandboxed app is granted ~/files/Videos (or Music/Pictures/Desktop), the user-dirs.dirs exposed inside its sandbox (and/or host user-dirs.dirs once that folder exists) points XDG_VIDEOS_DIR to "$HOME/files/Videos" rather than the read-only tmpfs "$HOME/files".

## Done when

- [ ] Inside a sandboxed app granted xdg-videos/xdg-music/xdg-pictures/xdg-desktop (where ~/files/<Folder> exists), XDG_*_DIR in user-dirs.dirs resolves to the writable "$HOME/files/<Folder>" rather than the read-only tmpfs "$HOME/files"
- [ ] Covered by an automated Flatpak per-folder test verifying an app can read XDG_VIDEOS_DIR and write directly into it

## Log

- 2027-01-01T19:29Z assigned: agent-folders-told
- 2027-01-01T19:30Z started
