---
id: T303
title: Compositor: the lesser findings left from the fullscreen readings
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T09:31Z
---

## Goal

What the outside readings of the compositor's fullscreen work (T263) found and that was not fixed before it landed, none of them a way to keep the person in a window:

- a window may ask to be maximized while it is flagged or in the quiet time after a take-out (it stays under the top layer, as ruled);
- state kept on a surface can outlive its toplevel (the way-out flag, an owed configure, a resize in progress);
- the pointer's focus is not refreshed after a popup is destroyed, after a top or left resize's commit, and at the end of a move;
- a button release reaches a client when the chord's press had no window under it;
- unmaximize by dragging the bar;
- eight lesser findings of the first reader, numbered 10 to 14, 16, 18 and 19 in T263's log.

Each gets its check first, seen to fail, then the fix. Placed after the first image to play with (T299).

## Done when

- [x] Each item fixed with its check, or ruled not a fault with the reason
- [x] Landed on main on a run the coordinator has read

## Log

- 2026-12-21T08:03Z From the base system's coordinator, 2026-12-21: our compositor does not remove its own control socket when it dies (wayland-N.control stayed after the last death of the start limit); the session's stop hook removes it now. To do here: remove it at exit where we can, and take over a stale one at start.
- 2026-12-21T08:29Z started: Started on kit/t303-lesser, branched from main at b260992b. Step one: list every item with its code location, then write the checks first.
- 2026-12-21T08:45Z Checks written first, in a new step `lesser` and `control_file` and two more in `stuck`; committed as 26f429e1.
  - On main's code (pixman) 17 of them fail: Astra 8, 10, 11, 12, 13 (unmap and a destroyed shown toplevel), 14, 16, 18, 19; F8 (a rounded window smaller than the spinner); the way out's press on no window, released on one; a popup under the pointer destroyed; unmaximize by a client's move; the control file left at SIGSEGV, SIGABRT and SIGBUS (SIGSEGV sent by kill did not even end the process: Rust's own handler returned).
  - Two pass on main and are kept as guards: the pointer at the end of a client's move, and a stale control socket taken over at start.
  - With the fixes all pass on pixman; clippy clean. Full suites next.
- 2026-12-21T09:00Z Fixes, per item:
  - Astra 10: a mode's refit no longer waits for the window to be shown, so a server frame asked before the first commit of a maximized window leaves the bar's room.
  - Astra 11: a maximized window is placed by the frame it has committed, and moved at the commit that changes it (its size still follows the frame it asked for).
  - Astra 12: one configure for a decoration request (the mode's, when the refit sent one).
  - Astra 13 and the state kept on a surface: a held-back configure is forgotten at unmap and when the toplevel is destroyed, shown or not; a resize's last commit is forgotten at a destroyed toplevel too. The way-out flag stays on the surface on purpose: a new toplevel must not lift it.
  - Astra 14 and the way out's press on no window: a press that went to no client and started nothing of ours keeps its release from clients; a new press of that button clears it.
  - Astra 16: a window put back on the usable area keeps room for its bar (one it has or has asked for).
  - Astra 18: a fullscreen window reports and hits no frame.
  - Astra 19: a covered surface's callback, once sent, arms no further wake-up.
  - D202 Astra 8: a translucent window's corner copies are darkened as its body, the opacity included.
  - F8: a rounded window smaller than the spinner gets none.
  - The pointer after a popup is destroyed: the focus is checked again.
  - Unmaximize by drag: a client's move request on a maximized window takes it out at the first motion, as our own bar does (window-frames.md updated; the old check of a refused move narrowed to resize).
  - The control file: removed at a death by SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGABRT, SIGQUIT, SIGHUP or SIGSYS (if still ours and in our own process), then the same signal; SIGKILL is left to the next start and the session's stop hook.
  - Ruled not a fault, with the reason:
  - Maximize while flagged or in the quiet time: allowed by the ruling written in window-frames.md (a maximized window is under the top layer and is no trap).
  - The pointer after a top or left resize's commit: every commit already asks for the check, and it runs once the grab ends.
  - The pointer at the end of a move: its check passes on main (kept as a guard).
  - A stale control socket at start: already taken over by listen() (kept as a guard).
  - Full suites with these fixes, before the last small change: pixman and GLES, 1 failure each, the old refused-move check, now narrowed. Rerunning both.
- 2026-12-21T09:15Z Pushed kit/t303-lesser: checks 26f429e1, fixes 1a542570. Both full suites passed locally on pixman and GLES (0 failed), clippy clean, 12 unit tests.
  - The first desktop run (50767424995) failed in its first step: main's workflow called os/tools/ci-apt-update by a relative path for two hours, since fixed on main. Merged main (7db6e713, nothing of the compositor changed) and pushed again: desktop run 50767644418.
  - The merge also started a kit run (50767644372) for kit changes that came from main; cancelled, nothing of mine in it.
  - One guard added after the first full run and not seen failing before its fix: a delivered press after a kept one whose release was lost gets its own release (the fix: a new press clears the kept button).
- 2026-12-21T09:31Z Desktop run 50767644418 on 7db6e713 passed: 878 checks, 0 failed, pixman and GLES on the arm64 runner. Ready for the coordinator to read and land.
- 2026-12-21T09:31Z On main (see the commit after eac9896d's line: kit/t303-lesser at 7db6e713, desktop run 50767644418 read by the coordinator: success). The source diff read by the coordinator, the fatal-signal handler line by line: it only stats and unlinks its own file (same device and inode, same process), then hands a processor fault back to the handler before it and gives a sent signal its default action; that also ends the case found on the way, a SIGSEGV sent with kill that did not end the compositor.
- 2026-12-21T09:31Z checked: Each item fixed with its check, or ruled not a fault with the reason
- 2026-12-21T09:31Z checked: Landed on main on a run the coordinator has read
- 2026-12-21T09:31Z done

## Result

The lesser findings of the outside readings are fixed or ruled, each with its check, and on main as 2f9b9209 (desktop run 50767644418 read by the coordinator; the source read by the coordinator).

Fixed: a maximized window's frame and its configures, a configure held back after an unmap, the release of a press that reached no client, the stuck look on translucent and very small rounded windows, the pointer after a popup goes, a maximized window dragged out by its app's own bar, and the control socket's file removed when the compositor dies of a fatal signal.

Ruled not faults, with the reason in the log: the pointer after a top or left resize, and maximize during the quiet time.
