---
id: T330
title: Shell surfaces: the system's appearance does not reach them (the strip draws dark beside light apps)
status: done
owner: unassigned agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:13Z
---

## Goal

Seen in the first pictures of the play set on the image (2026-12-21): the development strip, a shell surface, draws dark while the app windows beside it are light. Its design is the light chrome tone.

So the system's appearance reaches a window and not a shell surface. The bar, the dock and the notifications are shell surfaces: they would all be wrong the same way.

A shell surface follows the system's appearance, at start and when it changes.

## Done when

- [x] The cause found (where a window gets the appearance and a shell surface does not)
- [x] Fixed, with a check: a shell surface in light and in dark, and a change while it is up
- [x] Seen in a picture from the image

## Log

- 2026-12-21T10:52Z started
- 2026-12-21T11:12Z Where the appearance comes from (renderer at the pin, read): - A window takes it at creation from the Settings portal's color-scheme, else winit's own theme for the window, and follows changes (the portal worker redraws the windows it follows; winit sends ThemeChanged). - A shell surface is a renderer overlay on a raw layer surface: no winit window. It starts dark (overlay init), reads the portal once when shown (refresh_preferences_for_show: no answer keeps dark), and on Linux never hears a later answer or a change (the portal worker only redraws winit windows; the overlay's redraw path rechecks only on macOS and Windows). - So a strip shown before the portal answers, or with no answer at all, stays dark while windows beside it are light.
- 2026-12-21T11:12Z Reproduction in the headless session (remote): a shell bar and a window with bg-white dark:bg-black, no appearance set, with the session's bus and with no bus at all: both draw light there. The session's fallback answers light, so the image's case (no answer, or a late one) is not reproduced yet. - Asked the image agent what the portal answers on the image and whether it starts before the shell.
- 2026-12-21T11:32Z Cause found, with the image agent's reading of a session on the play image (run 50780190681): - The image has xdg-desktop-portal 1.22.1 with no backend, so it exports no Settings interface: the system's appearance is never answered, early or late. The renderer's fallback (gsettings, GTK's settings.ini) finds nothing on the image either. - With no answer, a window falls back to winit's theme for it (light on the image), while a shell surface (a renderer overlay on a layer surface, no winit window) keeps the overlay's starting value, dark. Hence the dark strip beside light apps. - Even with an answer, a shell surface on Linux would not follow a change: the portal worker wakes only winit windows, and the overlay rechecks only on macOS and Windows.
- 2026-12-21T11:32Z checked: The cause found (where a window gets the appearance and a shell surface does not)
- 2026-12-21T11:46Z Cause found by the framework agent and confirmed on the play image with the image agent: the image's desktop portal has no backend, so it offers no Settings interface and the system appearance is never answered.
  - With no answer a window falls back to its windowing library's theme (light), while a shell surface, which is a renderer overlay with no such window, keeps the overlay's starting value (dark). A shell surface on Linux would also not follow a later change of appearance.
  - Our test session answers light through a fallback the image does not have, so no check saw it.
  - Ruled: (b) a renderer patch on the fork (an overlay follows the portal's changes as windows do, and with no answer resolves as windows do), check first, by the framework agent after the edge fade's push. (a) a Settings backend on the image, so that there is a system appearance at all, is raised with the OS coordinator; (b) alone makes the strip match the apps on the first image.
- 2026-12-21T11:47Z Fix agreed with the coordinator: (b) a renderer patch, so that an overlay on Linux registers with the portal worker, rechecks on a change, and with no answer resolves as windows do. Check first, seen to fail. - (a), a Settings backend on the image, is raised with the OS coordinator by the kit coordinator.
- 2026-12-21T11:55Z The check, written first and seen to fail at the current pin (remote run 20261221-115303-e450, kit/t330-shell-appearance at 102c99df): a top bar and a window under a stand-in Settings portal on the session bus. - light and dark: PASS (the answer comes before the bar is shown). - change (light, then dark while shown): FAIL, the window turns black and the bar stays white. - late (light answered 4 s after each app asks): FAIL, the bar stays black and the window is white. This is the image's case. - none (a portal with no Settings interface): PASS, both white. - Correction to the earlier entry: the renderer's fallback does answer (light). What it answers comes after the strip is shown, and a shell surface never hears it.
- 2026-12-21T12:04Z The fix, as a renderer patch proposed under kit/patches/rune/proposed/overlay-appearance.patch (3 files, about 30 lines; kit/t330-shell-appearance at its head): - the portal worker also wakes the overlays that follow it, where it redraws the windows; - an overlay registers its wake when it connects (Linux, dbus); - each turn of a shown overlay on Linux rereads the appearance and applies a change, as macOS and Windows already do. - With the patch (remote run 20261221-115604-1960, at main's pin d4eb1a3f): shell-appearance light, dark, change, late and none all PASS; the shell part's 13 checks PASS.
- 2026-12-21T12:04Z checked: Fixed, with a check: a shell surface in light and in dark, and a change while it is up
- 2026-12-21T12:04Z Done-when 2 ticked on the patched renderer's result. It is on main only once the patch is on the fork and kit's pin moves; until then the shell-appearance part fails at the current pin (change and late), as it should.
- 2026-12-21T12:05Z Correction to the cause, from the framework agent's check: the renderer's fallback does answer light on the image. The fault is timing: the portal starts on demand and has no Settings interface, so the answer arrives after the strip is shown, and a layer-shell surface on Linux never heard of it (a window hears through its redraw).
  - The check was written first and seen to fail at the current pin on the two cases that matter (a change while shown; an answer 4 s late, the image's case), and passes with the patch (5 of 5, and the shell part's 13).
  - The patch is read by the coordinator and pushed to the fork (b928a1ff, tag pin-2026-12-21j). The pin moves on main after the edge fade's landing, in one commit with the new behaviour part.
- 2026-12-21T12:26Z The patch is on the fork as b928a1ff (tag pin-2026-12-21j). kit/t330-shell-appearance at 4b7d38a7 merges main (T315 in it), moves the pin to b928a1ff, deletes the proposed file, puts its note under In the pin, and makes the shell-appearance part live in shard 2. Workflow run 50800272483.
- 2026-12-21T13:03Z Run 50800272483 on 4b7d38a70e (pin b928a1ff) passed: every job on arm64 and x86_64, the macOS compile, and the partition check. shell-appearance runs in behaviour-2. - Left: Done-when 3, seen in a picture from the image. That needs kit-play pinned to a main that has this, which the coordinator schedules with the image agent.
- 2026-12-21T13:03Z Landed on main as 3fe20749 (branch head 4b7d38a7, run 50800272483 green on arm64 and x86_64 with the macOS compile; read by the coordinator; the two behaviour lists merged with main's spelling part, partition check PASS, 33 parts in 2 shards). The renderer's pin on main is b928a1ff.
  - Left: the strip seen light beside light windows in a picture from the image, with the play image's second push.
- 2026-12-21T14:56Z Seen on the second play image: the strip is light beside light windows.
- 2026-12-21T23:13Z checked: Seen in a picture from the image
- 2026-12-21T23:13Z done

## Result

Landed on main as 3fe20749, and seen on the second play image and again on main's own image: the strip is light beside light windows.
