---
id: T1492
title: Renderer: a shell surface draws the same picture twice after each frame somebody waits on
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:09Z
parent: T1377
---

## Goal

The menu bar, the launcher and the dock are shell surfaces. Each frame that an app waits on is drawn there twice, with the same pixels.

So a change that an app makes as the one before comes to the screen is shown two refreshes later, and not one. It is what T1377 found in windows, and its patch does not reach shell surfaces.

Read on a hosted runner under our compositor, with T1377's patch and without it: 30 changes made one after the other are 60 frames, 33.4 ms apart. A window with the patch makes 30 frames, 16.7 ms apart.

The cause is not known. The renderer's overlay has a quiet check of its own, and by reading it is asked for at the right place (`deliver_after_presented` in `crates/rune-host/src/overlay/after_presented.rs`). It takes effect only when the surface counts as resting then, and when the gate in `overlay/draw/present.rs` finds nothing else pending. Which of these fails has to be read from a run, not from the code.

The check is `packages/components/test/presented.py` (T1377), its part `presented`.

## Done when

- [x] The cause is shown: with it taken away the reading changes, and with it put back it returns
- [x] In a shell surface, one frame asked for is one frame drawn, and thirty changes made one after the other are thirty frames
- [x] The check 'presented' judges the shell surface's two lines that it only reports now

## Log

- 2026-12-24T18:57Z assigned: queued: a new agent, once T1377 is in the thirteenth build
- 2026-12-24T18:57Z Kit coordinator: third in the plan, beside T1390 (what is asked for reaches the screen within one refresh). It begins when T1377's branch is in the thirteenth build's tree, as its check is needed.
- 2026-12-24T19:10Z assigned: t1492-shell-frames
- 2026-12-24T19:10Z started
- 2026-12-24T19:12Z By reading: in the overlay's gate (overlay/draw/present.rs) the quiet check's mark is read at the top, and the word that a frame is on the screen is delivered further down in the same gate, so the mark it sets comes too late for that frame. Not yet shown by a run.
  - Trial job gh-51650609890 (arm64): the renderer at its pin with lines of output, the check's strip read as it is, with the mark read after the words, and as it is again.
- 2026-12-24T19:19Z Read in gh-51650609890: a shell surface never records what it presented, so the quiet check cannot be set at all (every frame says rests=false, compositor=true). The renderer's overlay refuses to rest with any compositor attached; kit attaches its scenes to every shell surface, and they draw nothing where there is no scene. A window's rule lets such a compositor rest. The order of the mark and the word may be a second fault.
  - gh-51651613779 takes each away and puts it back: as pinned, rest allowed, mark read late, both, as pinned.
- 2026-12-24T19:28Z Cause shown (gh-51651613779, arm64, software driver), the check's strip read five ways:
  - As pinned: 2 frames for each one asked for, 30 changes are 60 frames, 33.3 ms apart.
  - Overlay allowed to rest although a compositor that draws nothing of its own is attached: 1 frame each, 30 frames, 16.7 ms apart. Put back: 2 and 60.
  - Reading the quiet check's mark after the word changes nothing, alone, and is not needed. My first reading of the cause was wrong.
  - The repair is in the renderer: the overlay gets a window's rule for a compositor.
- 2026-12-24T19:28Z checked: The cause is shown: with it taken away the reading changes, and with it put back it returns
- 2026-12-24T19:30Z Repair built: kit/patches/rune/proposed/overlay-rests-with-compositor.patch against pin-2026-12-24m, and 'presented' now judges the shell surface's two counts (5970e3ce0 on kit/t1492-shell-frames).
  - gh-51653155375 (arm64): the check as pinned and with the patch, a caret, a fade and rest in a shell surface with each, and the shell surfaces' behaviour parts with the patch.
- 2026-12-24T20:01Z checked: In a shell surface, one frame asked for is one frame drawn, and thirty changes made one after the other are thirty frames
- 2026-12-24T20:01Z checked: The check 'presented' judges the shell surface's two lines that it only reports now
- 2026-12-24T20:01Z gh-51653155375 (arm64, software driver), read:
  - 'presented' as pinned fails on strip.asked (2 frames each) and strip.chain (60 frames, 33.4 ms), and on nothing else; with the patch every line passes (strip: 1 each, 30 frames, 16.7 ms).
  - In a shell surface, as pinned and with the patch alike: a focused field's caret 32 frames in 4 s, a 3 s fade 120 frames in its first 2 s, 0 frames at rest before and after.
  - The shell surfaces' behaviour parts with the patch: 893 PASS, 0 FAIL, 0 UNJUDGED.
  - Not run: x86_64, macOS, a real graphics card, the whole kit workflow (waits for the pin).
- 2026-12-24T20:04Z Kit coordinator: patch and check read and accepted. The renderer's pin is moved (707e8c59, tag pin-2026-12-24n), and the branch is in the fourteenth build's tree as one commit with it.
  - A full kit run on both processor types and macOS is started on that tree (kit/joint-n0, 9b52cf3ad). Nothing is left for the agent to do.
- 2026-12-24T20:33Z Kit coordinator: the new pin's whole run on arm64 is read (51658190825). The four checks of the menu bar's strip pass (one frame for each that is asked, 30 for 30, 16.7 ms apart), the window's as before, macOS 181 with no failure.
  - One job was red for a cause of its own: the launcher's test read a file while a line was being written to it, at a page's end. It reads whole lines now, and three more tests allow for the same. The next run of the fourteenth's tree shows it, x86_64 too.
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-24T22:03Z The fourteenth build's first joint run is read whole by the coordinator (51668083747, kit/joint-n1 at 4c6250ede): both processor types and both macOS versions, every job green, none of the thirteenth's checks missing on arm64. It closes when the build is on main.
- 2026-12-24T23:09Z done

## Result

On main in bdcc670ef: a menu bar or a panel draws each frame that somebody waits on once; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
