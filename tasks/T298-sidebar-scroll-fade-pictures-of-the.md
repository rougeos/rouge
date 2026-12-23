---
id: T298
title: Sidebar scroll fade: pictures of the scroll bar at the very top and the very bottom, to measure
status: done
owner: scroll bar pictures agent
area: kit
created: 2026-12-21
updated: 2026-12-22T18:16Z
preview: canvas kit/t298-bar-ends: Sidebar: scroll fade (compare)
---

## Goal

The owner, 2026-12-21:

"Also, the new scrollfade options look 90% good. I just still don't like the scrollbar end state. Can you take screenshots with the scrollbar all the way to the top and all the way to the bottom so that I can measure and decide?"

So: pictures of the sidebar with the scroll fade (the entries 'Sidebar: scroll fade (compare)' and '... scrolled to the end'), with the scroll bar showing, at rest at the very top and at the very bottom, exact to the pixel so that the owner can measure on them.

For each: the opaque and the translucent sidebar, light and dark, at scale 2, from our renderer in a real window (the bar only shows after a scroll, so a still picture of the entry does not have it).

With them, the numbers read from the same frames: the thumb's top and bottom against the content panel's top and bottom, against the first and last row, and against the window's edge and corner.

Nothing is changed in the look by this task: it is pictures and measurements for the owner's decision.

## Choice

The faded sidebar's scroll bar at its very top and very bottom, the pictures you asked for to measure and decide.

Open Page shows the ends enlarged four times, light and dark, with the distances in points.

- With the fade, the thumb ends exactly on the content panel's top and bottom lines: 8 pt above the window's bottom.
- A native Mac list keeps its thumb 3 pt inside the list's top and 10.5 pt above the window's bottom.

All 38 pictures (translucent, scale 1, other fade lengths) are in the checkout's build/t298 folder if you want more.

1. Inset like a native Mac list (3 pt at the top, 10.5 pt from the window's bottom)
2. Keep it on the panel's lines, as pictured
3. Other numbers (say which)

## Answer

- 2026-12-22T13:02Z wrote: Could we align it to the bottom of the panel corner radius? (At to the top for the bottom edge).

## Thread

- 2026-12-22T13:11Z agent, iteration 1: Iteration 1: a new switch, Scroll bar ends, in the entry, to put the faded sidebar's bar inside the panel's corners.
  - Open Preview, then pick Scroll bar ends (right column of switches). Scroll a sidebar to its top or bottom to bring the bar up.
  - On the panel's lines: as today, the default.
  - Inside: radius (10): each end 10 pt in from the panel's top and bottom lines, the panel's corner radius. That puts it 18 pt above the window's bottom.
  - Inside: curve's end (12.5): 12.5 pt in, where the corner's curve meets the straight side on paper (a continuous corner runs 1.25 radii along each side).
  - Measured on our pictures at scale 2 (the same light and dark, opaque and translucent):
  - Radius: the thumb's ends are exactly 10.0 pt from the panel's lines. It is 76 pt long instead of 81.
  - The panel's edge stops curving visibly 10.0 pt from its top and bottom lines: the last 2.5 pt of the curve stay within 2 levels of 255 of the straight side. So Inside: radius is where the curve ends to the eye.
  - Enlarged crops of both ends are in the checkout's build/t298/round1 folder (index.html).
  - My reading of your answer: the bar runs only along the panel's straight side, between the two corners.
  - Your turn: is Inside: radius the alignment you meant? Or the curve's end, or other numbers?
- 2026-12-22T15:49Z owner: On the panel lines for some reason doesn't actually look like "on the panel's lines". It looks like it goes beyond. Could we tweak it to be on the panel lines -2px or something?
- 2026-12-22T15:49Z agent, state: seen
- 2026-12-22T15:50Z agent, state: working on it: the bar 2 pt inside the panel's lines, a few minutes
- 2026-12-22T15:54Z agent, iteration 2: Iteration 2: Scroll bar ends has two new values, Lines − 1 and Lines − 2, which keep each end 1 or 2 pt inside the panel's lines.
  - Close the preview and open it again (it picks up the change on reopening), then pick Lines − 2 in Scroll bar ends. Scroll a sidebar to its top or bottom to bring the bar up.
  - Values now: Lines (today) · Lines − 1 · Lines − 2 · Radius (10) · Curve (12.5).
  - I took your 2px as 2 points (4 device pixels on your screen). If you meant 2 device pixels, that is Lines − 1.
  - Why Lines looks beyond the panel: the thumb's top is exactly level with the panel's top line (measured: 0.0 pt). But the panel's corner is rounded, so the panel's side next to the bar only starts about 10 pt lower. The thumb sits beside the curve, which makes it read as higher than the panel.
  - Measured at scale 2, the same light and dark, opaque and translucent:
  - Lines − 2: thumb 2.0 pt below the panel's top line and 2.0 pt above its bottom line (10 above the window's bottom). It is 80 pt long.
  - Lines − 1: 1.0 and 1.0 (9 above the window's bottom), 80 long.
  - Enlarged crops are in the checkout's build/t298/round2 folder (index.html).
  - Your turn: is Lines − 2 right, or another number?
- 2026-12-22T15:54Z agent: A correction: if the preview is already open, it has likely updated by itself (hot reload); reopening is only needed if the new values don't appear.
- 2026-12-22T15:55Z owner: Let's go for Lines -2 for now.
  - Also, I think there's too much space above the first header (favorites).
- 2026-12-22T15:55Z agent, state: seen
- 2026-12-22T15:55Z agent, state: Lines − 2 noted; working on the space above Favorites
- 2026-12-22T16:05Z agent, iteration 3: Iteration 3: a new switch, Above Favorites, sets how far the first section's title sits below the panel's top. Scroll bar ends now opens on Lines − 2, your choice.
  - In the preview, pick Above Favorites with the list at its top:
  - Today (4): the list's rows start 4 pt below the panel's top. The Favorites title's letters start 10.5 pt below the panel's top line.
  - 0: the letters start 6.5 pt below it.
  - −4: the letters start 2.5 pt below it. The first 1.5 pt of the letters then sit inside the 4 pt fade the list keeps at rest, so their tops are slightly faded.
  - The gap from the title to Favorites 1 is unchanged in all three (11.5 pt from the letters' bottom to the row). Only the space above the title moves. The window without the fade is not changed by this switch.
  - Measured on an off-screen render at scale 2 (light and dark identical).
  - Your turn: which one? Or another number?
- 2026-12-22T16:10Z owner: Let's do 0 for now. We'll need to tweak that further later anyway. This is already an improvement. Let the app coordinator know that we should scrollfade in all sidebars.
- 2026-12-22T16:10Z agent, state: seen
- 2026-12-22T16:11Z agent: Noted: 0 above Favorites, and the bar 2 pt inside the panel's lines; the entry now opens on both. Your note for the apps coordinator (scroll fade in all sidebars) goes to them through the kit coordinator.

## Done when

- [x] Pictures at the top and at the bottom, light and dark, opaque and translucent, with the bar showing, in a folder the owner can open
- [x] A table of the measured distances beside them
- [x] The owner has looked and said what the end state should be

## Log

- 2026-12-21T05:18Z started
- 2026-12-21T05:21Z Method: the agent canvas (headless sway, our software painter) in the workflow's container on the remote build machine, on main.
  - The entry opened, the stage at scale 2 (then 1), light and dark.
  - Each sidebar list moved away and then to offset 0 or to its maximum through the inspect interface's scroll (as fade.edges does), which shows the bar; the window pictured 0.12 s later from the renderer, again a moment later, and once more after the bar has gone (to find the thumb by difference).
- 2026-12-21T05:24Z First pictures read on the remote build machine (main at 180d000bc5): the thumb in each picture is black at alpha 0.50 over the sidebar (the token's full strength), and two pictures 0.07 s apart are identical in the bar's strip, so it is not mid-fade.
  - At each end, a further scroll past it leaves every row where it was: the list is truly at offset 0 or at its maximum.
- 2026-12-21T05:29Z Pictures and table delivered in the main checkout's gitignored build/t298/ (index.html, measurements.md, results.json; 38 window pictures with top and bottom crops, exact and x4).
  - Set: scroll fade and today, opaque and translucent, top and bottom, light and dark, at scale 2 and at scale 1; and the fade's three other length options (opaque, light, scale 2).
  - The length options do not move the bar: thumb at the same device pixels with all four.
  - Faded sidebar, scale 2: thumb top on the panel's top (0), thumb bottom on the panel's bottom (0), 8 above the window's bottom edge; last row's bottom on the panel's bottom; thumb 6 wide, 3 in from the sidebar's right edge, 81 long. As the docs say (T167, T176).
  - Today's sidebar: thumb top 8.5 below the panel's top, its bottom 4.5 above the window's bottom (3.5 below the panel's bottom). As the docs say.
  - AppKit, for comparison (scrolling.md): 3 from the list's top, 10.5 above a window's bottom edge.
  - Made on the remote build machine with the agent canvas, nothing on the owner's Mac; no commit, no branch.
- 2026-12-21T05:29Z checked: Pictures at the top and at the bottom, light and dark, opaque and translucent, with the bar showing, in a folder the owner can open
- 2026-12-21T05:29Z checked: A table of the measured distances beside them
- 2026-12-21T05:29Z The pictures are in the main checkout's build/t298/ (index.html, measurements.md, results.json): 38 window pictures from our renderer with crops of each end. The coordinator opened the top and the bottom pictures and the table: the bar is drawn at its full strength and at the true ends.
  - With the fade: the thumb's top is on the panel's top and its bottom on the panel's bottom (0 and 0), 8 points above the window's bottom; 6 wide, 3 from the sidebar's right edge.
  - Today's sidebar: the thumb starts 8.5 points below the panel's top and ends 3.5 points below the panel's bottom (4.5 above the window's bottom).
  - AppKit, for comparison: 3 from the top, 10.5 from the window's bottom.
- 2026-12-22T00:25Z preview: page Scroll bar pictures
- 2026-12-22T00:25Z asked: The faded sidebar's scroll bar at its very top and very bottom, the pictures you asked for to measure and decide. Open Page shows the ends enlarged four times, light and dark, with the distances in points. - With the fade, the thumb ends exactly on the content panel's top and bottom lines: 8 pt above the window's bottom. - A native Mac list keeps its thumb 3 pt inside the list's top and 10.5 pt above the window's bottom. All 38 pictures (translucent, scale 1, other fade lengths) are in the checkout's build/t298 folder if you want more. (1: Inset like a native Mac list (3 pt at the top, 10.5 pt from the window's bottom); 2: Keep it on the panel's lines, as pictured; 3: Other numbers (say which))
- 2026-12-22T00:25Z The pictures had been made on 2026-12-21 and never put to the owner (found by the board review of 2026-12-22). Eight of them, read by the coordinator, are now on a private page behind the task's Open Page, with the table, and the choice is in the inbox.
- 2026-12-22T13:02Z answered: Could we align it to the bottom of the panel corner radius? (At to the top for the bottom edge).
- 2026-12-22T13:03Z The owner answered, 2026-12-22T13:02Z: "Could we align it to the bottom of the panel corner radius? (At to the top for the bottom edge)."
  - The coordinator's reading, to be confirmed by the owner in the thread: the scroll bar's top end stops where the content panel's top corner curve ends, and its bottom end where the bottom corner's curve begins, so that the bar travels along the panel's straight side.
  - Given to the task's agent as a design round: a switch in the entry (today's ends, and inside the corners), pictures at both ends with the distances, then the owner's word.
- 2026-12-22T13:05Z Design round started on branch kit/t298-bar-ends (079a675c, [skip ci]).
  - The scroll fade entry has a new switch, Scroll bar ends: On the panel's lines (today, the default), Inside: radius (10), Inside: curve's end (12.5).
  - The inset comes from the card's radius token (rounded-window-card, 10 = the window's 18 less the 8 toolbar inset) and, for the curve, the continuous corner's 1.25 radii; 0 without the card (no corners there).
  - Pictures at both ends being made on the remote build machine, as before.
- 2026-12-22T13:11Z preview: canvas kit/t298-bar-ends: Sidebar: scroll fade (compare)
- 2026-12-22T13:11Z Iteration 1 posted (branch kit/t298-bar-ends at cdf68a3b, [skip ci]): the switch Scroll bar ends in the entry Sidebar: scroll fade (compare).
  - Pictures made on the remote build machine, the same method as before, now 24 (3 switch values, opaque and translucent, top and bottom, light and dark, scale 2): thumb at full strength and the list at its true end in each.
  - Inside: radius: thumb ends 10.0 pt from the card's top and bottom lines (18 above the window's bottom), 76 long. Inside: curve's end: 12.5 (20.5), 75 long. On the panel's lines: 0 (8), 81, as before.
  - The card's edge matches its straight side within 2 levels from 10.0 pt in at each end (opaque pictures; the translucent ones cannot be read so, the backdrop shows through).
  - Crops and table in the main checkout's gitignored build/t298/round1/.
- 2026-12-22T14:11Z Waiting on the owner's reply to iteration 1 since 13:11Z (no message in the thread after an hour). Nothing running meanwhile; the branch stays at cdf68a3b.
- 2026-12-22T15:50Z The owner, in the thread, 2026-12-22T15:49Z:
  - "On the panel lines for some reason doesn't actually look like \"on the panel's lines\". It looks like it goes beyond. Could we tweak it to be on the panel lines -2px or something?"
  - Working on it: a value 2 pt inside the panel's lines at each end (and 1 pt beside it, to compare), in the same switch.
- 2026-12-22T15:54Z Iteration 2 posted (branch at 398e01f6, [skip ci]): Lines − 1 and Lines − 2 in the switch, after the owner's remark of 15:49Z.
  - Measured on 24 pictures (remote build machine, scale 2): Lines − 2 puts the thumb 2.0 pt inside the card's top and bottom lines (10 above the window's bottom), 80 long; Lines − 1, 1.0 and 1.0 (9), 80 long.
  - Crops in the main checkout's gitignored build/t298/round2/.
- 2026-12-22T15:55Z The owner, in the thread, 2026-12-22T15:55Z:
  - "Let's go for Lines -2 for now."
  - Settled: the faded sidebar's bar ends 2 pt inside the content card's top and bottom lines (the switch's Lines − 2).
  - And: "Also, I think there's too much space above the first header (favorites)."
  - Working on it next, in the same entry.
- 2026-12-22T16:01Z The remote build machine has a queue (four runs waiting for its two slots); my run for the space above Favorites waits behind them since 15:58Z. Looking at an off-screen render on the Mac meanwhile, as the brief allows.
- 2026-12-22T16:05Z Iteration 3 posted (branch at 066ac8f6, [skip ci]): the Above Favorites switch (the faded list's content inset above its first row: 4 today, 0, −4), and Lines − 2 as the bar's default.
  - Measured on off-screen renders on the Mac (snapshot-mac, scale 2): the title's letters start 10.5, 6.5 and 2.5 pt below the card's top line; the gap from the title to the first row stays 11.5 pt.
  - At −4 the letters' top 1.5 pt fall in the 4 pt fade kept at rest.
  - The remote run for the same was stopped: it had waited 15 minutes behind four others and was no longer needed.
- 2026-12-22T16:11Z The owner, in the thread, 2026-12-22T16:10Z:
  - "Let's do 0 for now. We'll need to tweak that further later anyway. This is already an improvement. Let the app coordinator know that we should scrollfade in all sidebars."
  - Settled: the faded list's content inset above its first row is 0 (the title's letters 6.5 pt below the card's top line). With 15:55Z's Lines − 2, the entry now opens on both (branch at its new head, [skip ci]).
  - The request to the apps coordinator is outside this change: passed to the kit coordinator.
- 2026-12-22T16:12Z The coordinator read the thread: the owner settled both values for now ("Let's go for Lines -2 for now."; "Let's do 0 for now. We'll need to tweak that further later anyway. This is already an improvement."), and asked: "Let the app coordinator know that we should scrollfade in all sidebars." Passed to the apps coordinator word for word.
  - Rulings: the two values become the faded sidebar's own behaviour and the trial options go; the fade as the Sidebar's behaviour for every app is weighed next, on the agent's count of what it changes; then the checks and one run on the coordinator's word.
- 2026-12-22T16:14Z Verification phase, on the coordinator's word (16:12Z). Branch at 6c3b94e4 (main merged, [skip ci]).
  - The settled values are now the faded Sidebar's own: FADE_TOP_INSET 0, FADE_BAR_INSET 2 (unified layout), named constants with what they are measured against. The trial props and switches are gone.
  - fade.edges.bar now wants the thumb 2 pt inside the panel's lines; fade.edges.first-row wants the first title on the panel's top line (4 above the window without the fade).
  - changes.md (Note), design/components.md and docs/scrolling.md updated.
  - Next: the old values seen to fail and the new ones pass, on the remote build machine, scale 1 and 2.
- 2026-12-22T16:15Z Remote proof started at 6c3b94e4 (one job): npm ci, build, type check, fade part at scale 1 and 2 with the new values, then with the old values (FADE_TOP_INSET 4, FADE_BAR_INSET 0) put back to see them fail, then the pictures suite's count.
- 2026-12-22T16:17Z checked: The owner has looked and said what the end state should be
- 2026-12-22T16:19Z Done when 3 checked: the owner settled the ends ("Lines -2 for now") and the inset above Favorites ("Let's do 0 for now"), and the coordinator ruled that settles this change.
  - Waiting on the remote machine's queue for the proof run (queued since 16:15Z, behind about 10 jobs, T298 in the last group of the coordinator's order). One job only; not re-submitted.
- 2026-12-22T16:30Z The remote machine has not answered since 16:22Z ("cannot be reached"); the proof run 20261222-161553-9cbe stays submitted. Waiting, not re-submitting and not moving to a workflow run (coordinator's rule for today).
- 2026-12-22T16:39Z Proof run 20261222-161553-9cbe (remote, workflow's container), fade part:
  - New values, scale 1 and 2: 38 PASS, 0 FAIL each. Thumb 40 to 290 against panel 38 to 292 (2 inside each line); first item row 66 (4 above the flat window's 70); last row on 292.
  - Old values put back (inset 4, bar 0), scale 1 and 2: fade.edges.{light,dark}.bar and .first-row FAIL (thumb 38 to 292, first row 70), the rest PASS: the checks see the old ends.
  - Type check passed. Pictures suite running.
- 2026-12-22T16:43Z Proof run passed (381 s): type check; fade part 38 PASS / 0 FAIL at scale 1 and 2; with the old values the bar and first-row checks fail; pictures suite 786 pictures, 0 FAIL lines.
  - Main merged again (changes.md conflict resolved: entries kept, newest first). Head 86166f28, [skip ci]. Waiting for the coordinator's word for the one workflow run.
- 2026-12-22T16:44Z Workflow run 51113253927 started on 86166f28 (kit/tests/tools/ci x86), on the coordinator's word; the coordinator reads and lands it.
- 2026-12-22T17:23Z Landed on main as 1574610a, on run 51113253927 (head 86166f28, every job green on both architectures; 0 FAIL, 0 UNJUDGED in the five arm64 test logs the coordinator read). The change's own lines, light and dark: the bar's thumb at 40 and 290 against the panel's 38 and 292 (2 points inside), the last row's bottom on the panel's bottom, the first row at 66 with the fade against 70 without. The apps coordinator is told. Stays open until main's next run has seen it; the scroll fade as every sidebar's default is T539.
- 2026-12-22T18:16Z done

## Result

The sidebar's scroll bar ends were settled with the owner ("Let's go for Lines -2 for now." and, for the space above the first header, "Let's do 0 for now. We'll need to tweak that further later anyway."), and landed as 1574610a.

Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md).

The scroll fade in every sidebar, which the owner asked for in the same answer, is T539.
