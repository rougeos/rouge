---
id: T2047
title: Window frame: a title is centered in a window that shows no controls
status: done
owner: t2024-narrow-title
area: kit
created: 2026-12-27
updated: 2026-12-27T16:40Z
---

## Goal

Found with T2024, not new: an app's own window with no controls in it (full screen, or where the platform draws the title bar) and no toolbar keeps the room that balances the controls. So its title stands 31 points left of the window's center.

## Done when

- [x] In an app's own window that shows no controls (full screen, or a title bar of the platform's), a title without a toolbar is centered in the window; with controls it stays as it is
- [x] The case own- in the part title-room says so, seen red first

## Log

- 2026-12-27T12:37Z assigned: t2024-narrow-title
- 2026-12-27T12:37Z started
- 2026-12-27T12:39Z States where an app's own window shows no controls, all decided by the backend: full screen (macOS, and our compositor), a title bar shown or the platform's, Linux without our compositor, off-screen and canvas. A new node prop (needsWindowControls) lets the balance leave the layout with them.
- 2026-12-27T13:14Z Hosted job gh-52111931611 passed: title-room, shape and painter 146 PASS, 0 FAIL at one type (x1 session). Full screen and back on our compositor is in shape.py: title at 474.8 of 1000, back at 174.8 of 400.
  - Red with the old frame and row: shape.titled.fullscreen.centered (442.8). Red with the node always out of the layout: the two with-controls checks.
  - core.json made by the code; kit-core green. The prop is for WindowTitleRow only, said in its comment.
  - A picture comparison of old and new with controls is running.
- 2026-12-27T13:23Z Done on kit/t2047-title-without-controls at 2be1d0a14.
  - Old and new pictures of the sixteen title frames (gh-52114025740): 1463 pixels differ, all in the two frames with no controls; none elsewhere.
  - Looked at: with controls, full screen on our compositor, and the off-screen frames with none.
  - Not run: macOS full screen. No changes.md entry: no app has to do anything.
- 2026-12-27T13:23Z checked: In an app's own window that shows no controls (full screen, or a title bar of the platform's), a title without a toolbar is centered in the window; with controls it stays as it is
- 2026-12-27T13:23Z checked: The case own- in the part title-room says so, seen red first
- 2026-12-27T13:23Z Read whole at 2be1d0a14 and accepted for the forty-second version. The room that balances the controls is kept only while the window shows them; the backend decides it, so that an app renders nothing for it. Full screen and back is checked on our compositor. Not run: full screen on macOS.
- 2026-12-27T16:40Z done

## Result

On main with the forty-second version (c8de522f3): in a window that shows no controls of its own, a title is centered in the window.

Not run: full screen on macOS.
