---
id: T155
title: Window shadows: as large as macOS's for the selected window, in dark first
status: done
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-22T18:16Z
---

## Goal

The owner, 2026-12-18, after seeing the dark shadows of T142: "The new dark mode shadows are better, but the ones on windows are too small. MacOS windows have much bigger shadows when selected.

I'm sure you can find the actual values for the different states. No need to match macOS 100%, but the general feel should be similar."

## Choice

Window shadows, sized against macOS's.

To see: Foundations / Shadows / "Window shadows: macOS's size, before and after".

- Dark is on main: the selected window's shadow reaches 56 pt (macOS 55), down from 88.
- Light is unchanged. Values fitted the same way are behind the switch "Light window shadow: Proposed".

1. Keep dark, and take the proposed light too
2. Keep dark, and leave light as it is
3. Dark needs more work (say what)

Lean: 1

## Answer

- 2026-12-22T12:48Z option 1: Keep dark, and take the proposed light too; We'll tweak further later.

## Done when

- [x] macOS's window shadow measured, not guessed: for the selected (key) and the unselected window, in the light and the dark appearance, its extent on each side, its downward offset and its darkness by distance from the edge, as numbers;
  - ours today beside them
- [x] The window shadow tokens (selected and unselected) in dark give the same general feel as macOS's: about as large, about as dark, with the same clear difference between the selected window and the others;
  - in numbers beside macOS's
- [x] The other elevations (menus, popovers, tooltips, cards) are not changed;
  - the light window shadow is changed only if the owner says so (shown as a proposal if it is as far from macOS's as the dark one was)
- [x] A canvas entry shows a selected window over an unselected one, before and after, light and dark, on a plain ground and a wallpaper;
  - the cost of the larger shadow per frame stated for the software and the GPU painter
- [x] kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer by the coordinator

## Log

- 2026-12-18T06:45Z started
- 2026-12-18T06:55Z macOS measured in the test VM (macOS 27.0.1, 1x; a titled AppKit window captured with its shadow as alpha, key and with a second window key; numbers only, the captures stay in the VM).
  - Opacity at 2/4/8/16/24/32/48/64 pt below the window: light key .32 .31 .28 .22 .16 .10 .03 .01 (under 2% at 52 pt), light not key .16 .15 .11 .03 .01 0 (17 pt), dark key .56 .54 .49 .39 .27 .18 .05 .01 (55 pt), dark not key .34 .31 .22 .06 .01 0 (20 pt);
  - sides about 60% of the bottom, top about 20%; a 1 px rim of .95-.98 (dark) and .2-.4 (light).
  - One blurred layer fits each within 0.002 rms: dark key 0 18px 41px /0.73, not key 0 7px 17px /0.49; light key 0 18px 41px /0.42, not key 0 7px 17px /0.24.
  - Ours before T155, same measure on the snapshot: dark key .56 .49 .42 .35 .30 .25 .15 .08 (88 pt), so a little fainter near the window and larger, not smaller, than macOS's;
  - dark not key .36 .29 .25 .17 .11 .05 (41 pt), twice macOS's reach, so the step down from the selected window was weak.
  - Light key reaches 83 pt (macOS 52), light not key .10 .08 .05 (macOS .16 .15 .11), as far off as the dark.
- 2026-12-18T07:14Z Changed: the dark values of shadow-window (1 outline 90%, 0 18 41 at 73%) and shadow-window-inactive (1 outline 85%, 0 7 17 at 49%), one fitted layer each plus the outline, which macOS has too (its rim, 95-98% dark).
  - Ours now, same measure: dark selected .58 .56 .51 .40 .28 .18 .05 .01 (56 pt; macOS 55), not selected .36 .32 .23 .07 .01 (21 pt; macOS 20).
  - Light unchanged; the proposed light values (0 18 41 at 42%, 0 7 17 at 24%) are behind the switch in the new entry 'Window shadows: macOS's size, before and after', which measures as macOS within .01-.02.
  - Cost, Materials desktop drag, before/after interleaved: CPU on the remote machine, dark encode median 48.4/50.6/50.0 against 48.5/48.9/50.3 ms at scale 1, 109.7/110.4/109.9 against 107.5/108.9/108.9 at scale 2;
  - GPU in the macOS VM (Metal, 1x), interface thread per frame 3.3/4.1/4.1 against 3.0/4.1/4.2 ms, every frame at 60 Hz both ways.
  - No cost measured. Found: tests/bench/window_drag.py presses the middle of the Files window's top, which is now the toolbar's view control, so it does not drag (0 frames);
  - measured with a scratch copy that presses 330 pt in.
- 2026-12-18T07:18Z Remote pictures suite on b08dba2c: the new window-shadow check passed (7 of 7) at scale 1;
  - the suite stopped on checks.control-sizes ('Search, C small' text 0.01 pt off centre), which is not from this change: the same failure showed on kit/t151's tree without T155.
  - Clipping: in the Desktop prototype and the Materials desktop the window shadow is cut only by the screen's own edge (the desktop area clips, as a screen does);
  - the menu bar and dock are drawn over windows, as on macOS. macOS captures stay in the VM and under build/t155/apple (gitignored).
  - Merged origin/main (one conflict in snapshots.sh, both lines kept) and pushed kit/t155 at 8c407381 for the workflow.
- 2026-12-18T07:36Z Workflow run 50247003665 on 8c40738152 (kit/t155, origin/main merged): passed, every arm64 job and macOS; x86_64 still running when read.
  - Pictures: the entry's own snapshots under build/t155/v3 (scale 1 and 2), the desktops' under build/t155/desk-after.
  - Finished on my side for the coordinator to read; the light proposal waits for the owner.
- 2026-12-18T07:40Z Landed on main as beba2af6 (signed) on run 50247003665, read by the coordinator (arm64 and macOS green; x86_64 still running then).
  - Theme and TSX only: the owner's canvas reloaded it, healthy, 156 entries.
  - The entry 'Window shadows: macOS's size, before and after' rendered on the Mac's GPU renderer and looked at in dark: after, the selected window's shadow is denser and tighter than before (it reaches 56 pt where it reached 88), and the window that is not selected has a clearly smaller one.
  - To put to the owner as it is: by measurement macOS's shadow is not larger than ours was, it is darker close to the window, and the step between the two states is larger;
  - and the light values, behind the entry's switch.
- 2026-12-22T00:23Z asked: Window shadows, sized against macOS's. To see: Foundations / Shadows / "Window shadows: macOS's size, before and after". - Dark is on main: the selected window's shadow reaches 56 pt (macOS 55), down from 88. - Light is unchanged. Values fitted the same way are behind the switch "Light window shadow: Proposed". (1: Keep dark, and take the proposed light too; 2: Keep dark, and leave light as it is; 3: Dark needs more work (say what))
- 2026-12-22T12:48Z answered: option 1 (Keep dark, and take the proposed light too); We'll tweak further later.
- 2026-12-22T12:48Z The owner answered, 2026-12-22T12:48Z: "Keep dark, and take the proposed light too; We'll tweak further later."
  - So the proposed light window shadow becomes the default, for the selected and the unselected window. Given to the painter agent: the tokens, the canvas entry without its switch, the design notes, the pictures that change read one by one, and a run on both architectures. The real windows on our desktop take the same tokens through the painter's piece, so its pictures change too.
- 2026-12-22T12:48Z started
- 2026-12-22T12:49Z The owner, 2026-12-22, to the coordinator, on their answer: "I meant 'we'll tweak further later TOO'. For now we can go with the proposed values."
  - So the proposed light values land as they are; a later round on the window shadows, light and dark, is the owner's to open.
- 2026-12-22T12:52Z Started on kit/t155-light-shadow from main c0a9e56e.
  - shadow-window and shadow-window-inactive take the light values the owner chose (0 18 41 at 42%, and 0 7 17 at 24%), in the same layer as dark's, with light-dark colors; dark draws as before.
  - The largest window shadow reach is now 59 points in both appearances (light's was 104), so the compositor's SHADOW_REACH_MAX goes from 104 to 59. The piece at scale 2 and radius 18 goes from 489 to 309 pixels a side. Its check, the painter check and the docs are updated.
  - The input region around a window does not depend on the shadow (the resize band is 8 points, EDGE_BAND).
  - The canvas entry loses its switch. The window checks now judge light against macOS's as they judge dark, and the elevation check no longer asks the window's light values to be unchanged.
  - Pushed 944e6e37 [skip ci]; measuring the entry on the remote machine.
- 2026-12-22T12:59Z Light measured on the entry's snapshot (remote machine, scale 2; scale 1 within .01), with shadows-window-macos.mjs, after the change. Opacity below the window's bottom edge at 2, 4, 8, 16, 24, 32, 48 and 64 pt, then where it falls under 2%:
  - Light, selected: .33 .32 .29 .23 .16 .10 .03 0; 51 pt. macOS: .32 .31 .28 .22 .16 .10 .03 .01; 52 pt. Before: 83 pt.
  - Light, not selected: .18 .16 .11 .04 0 0 0 0; 18 pt. macOS: .16 .15 .11 .03 .01 0 0 0; 17 pt. Before: 13 pt.
  - Dark is unchanged: 56 and 21 pt.
  - Every shadows-window-macos line passes, light now judged as dark; no shadows-elevation line fails.
  - Cost on the CPU painter, the Materials desktop drag, light, before and after interleaved (median encode per frame):
  - scale 1: 23.27, 23.46, 22.91 ms before; 21.54, 21.78, 22.12 after.
  - scale 2: 55.76, 56.12, 55.45 before; 52.07, 53.59, 51.85 after.
  - The GPU painter was not measured: one layer over a smaller area instead of two.
  - The compositor's shadow piece at scale 2 and radius 18: 309 pixels a side instead of 489 (0.38 MB instead of 0.96).
  - Pushed 7739e451 with [x86_64] [painter] for the full run.
- 2026-12-22T13:04Z The compositor's change (frames.rs and its check) came in the [skip ci] commit, so its workflow did not start on the push. I started it by hand on the branch: desktop run 51064590349. The kit run is 51063542755 at 7739e451.
- 2026-12-22T13:25Z Run 51063542755 at 7739e451: every arm64 job passed. painter, conformance and unit-pictures pass, and so do the four behaviour shards.
  - The x86_64 test jobs were cancelled after 6m30s. No push came to the branch, so the cause is not known; I asked the coordinator before starting them again.
  - The compositor workflow, started by hand (run 51064590349), passed: shadow_reach accepts the 59-point reach at scale 1 and 2.
  - Pictures, arm64, against main's run 51063183671 (a713353a, the same kit/ tree as this branch's base):
  - 100 of 782 differ: 96 light pictures with windows, and the window-shadows entry in light and dark at both scales. The entry differs because its layout lost the third column.
  - No other dark picture differs.
  - In every one, each changed pixel is the same colour scaled on every channel (a black shadow's opacity), except one pixel rounded at a channel of 10 or 11.
  - Finding: inside translucent sidebars (Sidebar scroll fade compare, Materials) up to 2 levels change over most of the sidebar. The window's shadow is drawn under the window too, and shows through its translucent material: about .44 under the old light layers against .42 under the new one. The opaque sidebar shows 0 changed.
  - Three side by side (before, after, difference) are under the worktree's build/t155/.
- 2026-12-22T13:26Z The agent's report, 2026-12-22T13:25Z: head 7739e451 on kit/t155-light-shadow. arm64 passed on run 51063542755 (the painter's and the window-shadow checks included); the compositor's run 51064590349 passed. The run's x86_64 jobs were cancelled from outside at 13:24:56Z with every other branch run; held until the cause is known.
  - The coordinator looked at the before, after and difference pictures of windows on a desktop in light: only the shadow's ring differs, the windows' insides not at all, and the new shadow is tighter and closer under the window.
  - A finding beside it, older than this change: a shadow shows through its own translucent box (T490).
- 2026-12-22T13:45Z Waiting on runners: the coordinator restarted run 51063542755's cancelled x86_64 jobs at about 13:31Z. At 13:51Z all six were still queued, none started.
- 2026-12-22T14:33Z x86_64 pictures of run 51063542755 (second attempt) against main's run 51063183671: the same 100 of 782 differ as on arm64, no other. 98 are light; the 2 dark ones are the window-shadows entry, whose layout changed. Every changed pixel is shadow-like, but for the same single rounded pixel.
- 2026-12-22T15:07Z Run 51063542755 passed on both architectures (the x86_64 test jobs on their second attempt). The window-shadow lines pass on x86_64 as on arm64.
  - Merged origin/main as 3779bdb3, pushed with [skip ci]: changes.md kept both sides, no source file met. The merged head's checks run on the remote machine (20261222-150737-b6bc).
- 2026-12-22T15:08Z Run 51063542755 on 7739e451 read by the coordinator: every job green on arm64, x86_64 (second attempt) and macOS. The unit pictures' job on each architecture: 674 PASS, no FAIL, none unjudged; the window shadow lines read on both, the same values: light selected falls under 2% at 50 and 51 pt at the two scales (macOS 52), light unselected at 17 pt (macOS 17), dark selected at 55 (55), dark unselected at 20 (20).
  - Landing waits on the remote proof of the merge with main (3779bdb3), as T492 says for today.
- 2026-12-22T15:20Z Merged head 3779bdb3 checked on the remote machine (run 20261222-150737-b6bc): build, typecheck, unit pictures (snapshots 562 PASS 0 FAIL, as the workflow run), autocorrect suite, painter and autocorrect behaviour (58 PASS) all passed.
  - Against main's theme and shadows entry: 11 of 178 compared pictures differ, all light windows and the shadows entry; no autocorrect picture. That run stopped at 178 of 786, so the comparison is partial; the autocorrect entry draws no window or shadow token.
  - Sent to the coordinator.
- 2026-12-22T15:22Z Landed on main as d33469c7, from the merged head 3779bdb3 (the list of changes resolved by hand, both entries kept; the tree equals the branch on every file the change touches).
  - Read before landing: the branch's run 51063542755, green on both architectures and macOS, and the remote proof of the merged head (run 20261222-150737-b6bc: build, type check, 562 pictures, the painter's and the autocorrect's parts, 0 FAIL).
  - The coordinator looked at the before and after of the windows on a desktop: the light shadow is tighter and closer to the window, the windows unchanged.
  - Main's runs 51094405084 (kit) and 51094405002 (desktop) are the check of T471, T331 and T155 together.
- 2026-12-22T15:23Z Landed on main as d33469c7 (coordinator). Removed my leftovers from the remote slot (about 185 MB) and the local picture downloads.
- 2026-12-22T16:04Z Main's desktop run 51094405002 on d33469c7, read by the coordinator: the four parts 524, 653, 523 and 739 PASS, no FAIL; the shadow lines pass on both renderers (the active frame's shadow 24 points and no further, the inactive 12, none when maximized). One UNJUDGED, not of this change: the frame-time gauge would not judge on a loaded runner (it measured 2.58 ms mean, 3.11 ms at p95, against a bound of 16.7). The framework's half waits for main's kit run 51094405084, in progress.
- 2026-12-22T16:13Z Main's kit run 51094405084 on d33469c7 read by the coordinator: every job green on arm64, x86_64 and macOS; per job no FAIL and nothing unjudged on arm64 (on x86_64 the parts that need our compositor are not judged, by design: the compositor is built for arm64 only). Main's two desktop runs (51094405002, 51094517999) green, no FAIL. The task stays open only for the coordinator's own look at the entry from the Mac's renderer, at the next rebuild of the owner's canvas.
- 2026-12-22T17:53Z Still open on purpose: the shadows landed (the owner: "For now we can go with the proposed values.") and the coordinator's own look at them in the owner's canvas waits for the next rebuild of it, held for the frost material (T061), whose landing run is in flight, so that the Mac compiles once. No agent is at work on this task.
- 2026-12-22T18:16Z checked: macOS's window shadow measured, not guessed: for the selected (key) and the unselected window, in the light and the dark appearance, its extent on each side, its downward offset and its darkness by distance from the edge, as numbers;
- 2026-12-22T18:16Z checked: The window shadow tokens (selected and unselected) in dark give the same general feel as macOS's: about as large, about as dark, with the same clear difference between the selected window and the others;
- 2026-12-22T18:16Z checked: The other elevations (menus, popovers, tooltips, cards) are not changed;
- 2026-12-22T18:16Z checked: A canvas entry shows a selected window over an unselected one, before and after, light and dark, on a plain ground and a wallpaper;
- 2026-12-22T18:16Z checked: kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer by the coordinator
- 2026-12-22T18:16Z done

## Result

Window shadows are sized against macOS's, in light and in dark, for the selected and the unselected window.

The owner, 2026-12-22: "For now we can go with the proposed values." A later round on them is the owner's to open.

The selected window's shadow is 0 18 41 at 42% in light (it ends 51 pt below the window, against 52 measured on macOS; it was 83) and the same shape at 73% with a dark outline in dark. The unselected one is 0 7 17. The other elevations are unchanged.

Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md). The coordinator looked at the entry "Window shadows: macOS's size, before and after" from the Mac's renderer, light and dark, on 2026-12-22. One wart left in that entry: its first panel keeps a white ground and its light caption in the dark picture.
