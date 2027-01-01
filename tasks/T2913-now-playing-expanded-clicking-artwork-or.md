---
id: T2913
title: Now playing expanded: clicking artwork or title/artist opens the playing app
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T555
---

## Goal

In the expanded Now Playing panel, clicking the album art or the track title/artist should bring forward (or open/unminimize) the playing app and close the panel.

Owner, 2026-12-31 (M1 Air on Image 34):

Other thing: In now playing expanded, clicking on art or title/artist should open the playing app.

Use the known playing app identity (from T825 / MPRIS player ownership) to activate and focus the playing app's window (unminimizing or switching workspace if needed, or calling MPRIS Raise / launching the app if it has no open window), and dismiss the expanded Now Playing panel cleanly. Keep transport controls and the playback bar unaffected.

## Done when

- [x] Clicking the artwork or the title/artist region in the expanded Now Playing panel activates/opens the playing app and closes the expanded panel.
- [x] Gracefully handles minimized windows, windows on another desktop, and players whose app cannot be identified (no crash, no broken click state).
- [x] Verified with menu-bar behavior checks on both architectures and landed on main.

## Log

- 2026-12-31T09:37Z assigned: t2913-open-player
- 2026-12-31T09:44Z started
- 2026-12-31T09:44Z Built: in the expanded panel the picture with the title and artist is one button. It does what the app's dock icon does, through one shared press. The hosted checks come next.
- 2026-12-31T10:04Z Hosted arm64 run: the new checks pass, and the ones for opening the app fail on the old source. Panel and pressed look seen in pictures. Now running the same on x86_64, and the dock's own checks on both.
- 2026-12-31T10:19Z Ready for review on branch kit/t2913-open-player (b961258bfa).
  - New checks pass on arm64 and x86_64; the ones for opening the app fail on the old source.
  - The dock's unit tests pass on arm64 and its behaviour checks on x86_64. On arm64 the dock's behaviour checks were not judged: the job had no compositor.
- 2026-12-31T10:44Z Read by the coordinator and accepted for the 86th build.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z checked: Clicking the artwork or the title/artist region in the expanded Now Playing panel activates/opens the playing app and closes the expanded panel.
- 2026-12-31T16:42Z checked: Gracefully handles minimized windows, windows on another desktop, and players whose app cannot be identified (no crash, no broken click state).
- 2026-12-31T16:42Z checked: Verified with menu-bar behavior checks on both architectures and landed on main.
- 2026-12-31T16:42Z done

## Result

A press on the picture, the title or the artist in Now Playing opens the player, as its icon in the dock does, and closes the panel.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
