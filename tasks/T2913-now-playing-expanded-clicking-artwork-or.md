---
id: T2913
title: Now playing expanded: clicking artwork or title/artist opens the playing app
status: queued
owner: t2913-open-player
area: kit
created: 2026-12-31
updated: 2026-12-31T09:37Z
parent: T555
---

## Goal

In the expanded Now Playing panel, clicking the album art or the track title/artist should bring forward (or open/unminimize) the playing app and close the panel.

Owner, 2026-12-31 (M1 Air on Image 34):

Other thing: In now playing expanded, clicking on art or title/artist should open the playing app.

Use the known playing app identity (from T825 / MPRIS player ownership) to activate and focus the playing app's window (unminimizing or switching workspace if needed, or calling MPRIS Raise / launching the app if it has no open window), and dismiss the expanded Now Playing panel cleanly. Keep transport controls and the playback bar unaffected.

## Done when

- [ ] Clicking the artwork or the title/artist region in the expanded Now Playing panel activates/opens the playing app and closes the expanded panel.
- [ ] Gracefully handles minimized windows, windows on another desktop, and players whose app cannot be identified (no crash, no broken click state).
- [ ] Verified with menu-bar behavior checks on both architectures and landed on main.

## Log

- 2026-12-31T09:37Z assigned: t2913-open-player
